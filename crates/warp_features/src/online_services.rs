use crate::FeatureFlag;

/// Flags forced off in local-only mode because they need Warp's servers, an account, or the
/// cloud. The agent UI itself (agent view, prompt chip, toolbar, tips, web search/fetch UI,
/// conversation management) is not listed: it works against the local provider, so it follows
/// the flag's normal channel default instead.
pub(super) fn is_online_services_only(feature: FeatureFlag) -> bool {
    matches!(
        feature,
        FeatureFlag::Autoupdate
            | FeatureFlag::CloudObjects
            | FeatureFlag::FetchChannelVersionsFromWarpServer
            | FeatureFlag::CreatingSharedSessions
            | FeatureFlag::ViewingSharedSessions
            | FeatureFlag::AutoupdateUIRevamp
            | FeatureFlag::ForceLogin
            | FeatureFlag::UsageBasedPricing
            | FeatureFlag::DriveObjectsAsContext
            | FeatureFlag::CloudEnvironments
            | FeatureFlag::CreateEnvironmentSlashCommand
            | FeatureFlag::ProviderCommand
            | FeatureFlag::IntegrationCommand
            | FeatureFlag::ArtifactCommand
            | FeatureFlag::AgentSharedSessions
            | FeatureFlag::AmbientAgentsCommandLine
            | FeatureFlag::ScheduledAmbientAgents
            | FeatureFlag::CloudMode
            | FeatureFlag::CloudModeFromLocalSession
            | FeatureFlag::CloudModeImageContext
            | FeatureFlag::HandoffCloudCloud
            | FeatureFlag::HandoffLocalCloud
            | FeatureFlag::CloudModeHostSelector
            | FeatureFlag::WarpManagedSecrets
            | FeatureFlag::TeamApiKeys
            | FeatureFlag::CloudConversations
            | FeatureFlag::AmbientAgentsRTC
            | FeatureFlag::ConversationArtifacts
            | FeatureFlag::SyncAmbientPlans
            | FeatureFlag::OzPlatformSkills
            | FeatureFlag::OzIdentityFederation
            | FeatureFlag::OzLaunchModal
            | FeatureFlag::OpenWarpLaunchModal
            | FeatureFlag::OrchestrationLaunchModal
            | FeatureFlag::OzHandoff
            | FeatureFlag::ConversationApi
            | FeatureFlag::HOAOnboardingFlow
            | FeatureFlag::HOARemoteControl
            | FeatureFlag::HOANotifications
            | FeatureFlag::CloudModeSetupV2
            | FeatureFlag::CloudModeInputV2
            | FeatureFlag::APIKeyManagement
            | FeatureFlag::CloudAgentRunners
    )
}
