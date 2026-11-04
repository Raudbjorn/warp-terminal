//! Decides whether an agent request should be served by the local agent loop
//! (`crates/local_agent`) instead of the Warp API server.
//!
//! This build always runs the agent loop locally. A request routes locally
//! when the selected base model belongs to one of the user's custom endpoints
//! (its `config_key` appears in `settings.custom_model_providers`), that
//! endpoint speaks a wire protocol the engine implements (OpenAI Chat
//! Completions or OpenAI Responses), and the input is of a kind the local
//! engine supports (user queries, tool call results, and passive prompt
//! suggestions). Anything else is blocked rather than forwarded — the client
//! never talks to the Warp API server.

use api::request::settings::custom_model_providers::{
    CustomEndpointSchema, CustomModel, CustomModelProvider,
};
use warp_multi_agent_api as api;

const ANTHROPIC_MESSAGES_UNSUPPORTED: &str = "the selected model's endpoint uses the Anthropic \
     Messages schema, which the local agent loop does not support yet (switch the endpoint to \
     OpenAI Chat Completions or OpenAI Responses)";
const RESUME_UNSUPPORTED: &str = "the local agent loop cannot resume an interrupted request yet \
     (send your message again)";
const UNRECOGNIZED_SCHEMA: &str =
    "the selected model's endpoint uses an API schema this build does not recognize";

/// A resolved local route: the endpoint to call plus the `config_key` the
/// adapter reports back in `TokenUsage`/`ModelUsed` events.
#[derive(Debug, Clone)]
pub(crate) struct LocalRoute {
    pub endpoint: local_agent::LocalEndpointConfig,
    pub config_key: String,
}

/// What `generate_multi_agent_output` should do with a request.
#[derive(Debug)]
pub(crate) enum RequestDisposition {
    /// Serve the request locally via the resolved route.
    Local(LocalRoute),
    /// Forward the request to the Warp API server (the legacy path). This build
    /// never produces it on the native path — the local loop is always on — but
    /// the variant is retained so the request type stays total.
    #[allow(dead_code)]
    Server,
    /// The request cannot be served locally. It must NOT reach the server;
    /// surface the carried reason as an error instead. This is a hard guard:
    /// the client never talks to the Warp API server, so a request that doesn't
    /// resolve locally fails loudly rather than silently leaking prompts (and
    /// referencing tasks the server never created — see the "non-existent
    /// task" failure mode).
    BlockedFromServer(&'static str),
}

/// Decides whether a request is served locally or blocked. Nothing reaches the
/// server: the only two outcomes are [`RequestDisposition::Local`] and
/// [`RequestDisposition::BlockedFromServer`].
pub(crate) fn route_request(request: &api::Request) -> RequestDisposition {
    if let Some(route) = resolve_local_route(request) {
        return RequestDisposition::Local(route);
    }
    RequestDisposition::BlockedFromServer(block_reason(request))
}

/// Explains why a request did not resolve to a local route. Reached only after
/// [`resolve_local_route`] returned `None`, so exactly one of the preconditions
/// failed.
fn block_reason(request: &api::Request) -> &'static str {
    let input_type = request
        .input
        .as_ref()
        .and_then(|input| input.r#type.as_ref());
    // The host sends this after a failed request. The failed attempt's task
    // messages were rolled back, so there is nothing to continue from.
    if matches!(
        input_type,
        Some(api::request::input::Type::ResumeConversation(_))
    ) {
        return RESUME_UNSUPPORTED;
    }
    if !input_type.is_some_and(is_supported_input) {
        return "the local agent loop does not support this kind of request";
    }
    match find_custom_model(request) {
        None => "the selected model is not a custom endpoint model",
        Some((provider, _)) => engine_schema(provider.schema)
            .err()
            // A supported input and schema resolve, so this is purely defensive.
            .unwrap_or("the selected model could not be resolved to a custom endpoint"),
    }
}

pub(crate) fn resolve_local_route(request: &api::Request) -> Option<LocalRoute> {
    if !is_supported_input(request.input.as_ref()?.r#type.as_ref()?) {
        return None;
    }

    let (provider, custom_model) = find_custom_model(request)?;
    let schema = engine_schema(provider.schema).ok()?;
    Some(LocalRoute {
        endpoint: local_agent::LocalEndpointConfig {
            base_url: provider.base_url.clone(),
            api_key: provider.api_key.clone(),
            model_slug: custom_model.slug.clone(),
            schema,
        },
        config_key: custom_model.config_key.clone(),
    })
}

/// Finds the custom endpoint provider and model whose `config_key` matches the
/// request's selected base model, regardless of the endpoint's schema.
fn find_custom_model(request: &api::Request) -> Option<(&CustomModelProvider, &CustomModel)> {
    let settings = request.settings.as_ref()?;
    let model = &settings.model_config.as_ref()?.base;
    settings
        .custom_model_providers
        .as_ref()?
        .providers
        .iter()
        .find_map(|provider| {
            provider
                .models
                .iter()
                .find(|custom_model| custom_model.config_key == *model)
                .map(|custom_model| (provider, custom_model))
        })
}

/// Maps a provider's proto schema tag to the wire protocol the engine speaks,
/// or the reason it cannot be served locally.
fn engine_schema(schema: i32) -> Result<local_agent::EndpointSchema, &'static str> {
    match CustomEndpointSchema::try_from(schema) {
        Ok(CustomEndpointSchema::OpenaiChatCompletions) => {
            Ok(local_agent::EndpointSchema::ChatCompletions)
        }
        Ok(CustomEndpointSchema::OpenaiResponses) => Ok(local_agent::EndpointSchema::Responses),
        Ok(CustomEndpointSchema::AnthropicMessages) => Err(ANTHROPIC_MESSAGES_UNSUPPORTED),
        Err(_) => Err(UNRECOGNIZED_SCHEMA),
    }
}

/// The local engine understands the plain agent-loop inputs and passive
/// prompt suggestions. Everything else (code review, environment
/// creation, skills, orchestration, ...) is hard-blocked by
fn is_supported_input(input_type: &api::request::input::Type) -> bool {
    use api::request::input::user_inputs::user_input::Input;
    match input_type {
        api::request::input::Type::UserInputs(user_inputs) => {
            user_inputs.inputs.iter().all(|user_input| {
                matches!(
                    user_input.input,
                    Some(
                        Input::UserQuery(_)
                            | Input::ToolCallResult(_)
                            // Sent alongside a query when the user accepts a
                            // passive suggestion, to bring it into context.
                            | Input::PassiveSuggestionResult(_)
                    )
                )
            })
        }
        api::request::input::Type::GeneratePassiveSuggestions(_) => true,
        _ => false,
    }
}

/// Model IDs the model picker falls back to when no local model names are configured. The
/// request carries the picker's ID as the selected base model, so each must resolve to a real
/// model on the endpoint or the request is blocked.
const FALLBACK_PICKER_MODEL_IDS: [&str; 4] =
    ["auto", "auto-coding", "auto-efficient", "cli-agent-auto"];

/// The `[agents.local_openai]` settings an agent request needs, copied out of `AISettings`.
pub(crate) struct LocalOpenAiEndpoint<'a> {
    pub base_url: &'a str,
    pub api_key: &'a str,
    pub use_responses_api: bool,
    /// The configured command model; the model used when no agent model names are configured.
    pub fallback_model: &'a str,
    /// Model names the picker offers (their IDs are the names themselves).
    pub model_names: &'a [String],
}

/// Builds the custom endpoint provider that makes the Local AI settings usable for agent chat.
///
/// The local agent loop only serves models listed in `custom_model_providers`, so without this
/// a user who configured Local AI would see every agent request blocked. Each model name maps to
/// itself; the picker's built-in `auto*` IDs map to the first configured name, or to the command
/// model when none is configured. Returns `None` when there is no endpoint or no model to call.
pub(crate) fn local_openai_provider(
    endpoint: &LocalOpenAiEndpoint<'_>,
) -> Option<CustomModelProvider> {
    let base_url = endpoint.base_url.trim();
    if base_url.is_empty() {
        return None;
    }

    let mut names: Vec<&str> = Vec::new();
    for name in endpoint.model_names.iter().map(|name| name.trim()) {
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    let default_model = names
        .first()
        .copied()
        .unwrap_or_else(|| endpoint.fallback_model.trim());
    if default_model.is_empty() {
        return None;
    }

    let model = |config_key: &str, slug: &str| CustomModel {
        slug: slug.to_owned(),
        config_key: config_key.to_owned(),
        reasoning_effort: String::new(),
    };
    let mut models: Vec<CustomModel> = names.iter().map(|name| model(name, name)).collect();
    for id in FALLBACK_PICKER_MODEL_IDS {
        if !names.contains(&id) {
            models.push(model(id, default_model));
        }
    }

    let schema = if endpoint.use_responses_api {
        CustomEndpointSchema::OpenaiResponses
    } else {
        CustomEndpointSchema::OpenaiChatCompletions
    };
    Some(CustomModelProvider {
        base_url: base_url.to_owned(),
        api_key: endpoint.api_key.to_owned(),
        schema: schema as i32,
        models,
    })
}

/// Adds `provider` after the user's own custom endpoints, so a model the user configured by hand
/// is matched first.
pub(crate) fn with_local_openai_provider(
    existing: Option<api::request::settings::CustomModelProviders>,
    provider: Option<CustomModelProvider>,
) -> Option<api::request::settings::CustomModelProviders> {
    let Some(provider) = provider else {
        return existing;
    };
    let mut merged = existing.unwrap_or_default();
    merged.providers.push(provider);
    Some(merged)
}

#[cfg(test)]
#[path = "local_route_tests.rs"]
mod tests;
