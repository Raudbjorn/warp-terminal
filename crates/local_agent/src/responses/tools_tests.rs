use super::*;

fn tool(parameters: Value) -> ToolDefinition {
    ToolDefinition {
        name: "t".to_string(),
        description: "d".to_string(),
        parameters,
    }
}

fn parameters_of(parameters: Value) -> Value {
    function_tool(&tool(parameters))["parameters"].clone()
}

fn strict_of(parameters: Value) -> bool {
    function_tool(&tool(parameters))["strict"] == true
}

#[test]
fn builds_a_flat_function_tool() {
    let parameters = json!({
        "type": "object",
        "properties": { "command": { "type": "string", "description": "what to run" } },
        "required": ["command"],
        "additionalProperties": false,
    });

    let payload = function_tool(&tool(parameters.clone()));

    assert_eq!(
        payload,
        json!({
            "type": "function",
            "name": "t",
            "description": "d",
            "parameters": parameters,
            "strict": true,
        })
    );
}

#[test]
fn a_well_formed_schema_is_left_untouched() {
    let parameters = json!({
        "type": "object",
        "properties": {
            "path": { "type": "string", "description": "file" },
            "mode": { "type": "string", "enum": ["r", "w"] },
            "lines": { "type": ["integer", "null"], "minimum": 1 },
            "tags": { "type": "array", "items": { "type": "string" } },
            "target": { "$ref": "#/$defs/target" },
            "either": { "anyOf": [{ "type": "string" }, { "type": "number" }] },
        },
        "required": ["path"],
        "$defs": { "target": { "type": "object", "properties": { "id": { "type": "string" } } } },
    });

    assert_eq!(parameters_of(parameters.clone()), parameters);
}

#[test]
fn normalization_is_idempotent() {
    let messy = json!({
        "properties": {
            "a": {},
            "b": { "type": "array" },
            "c": { "type": "string", "nullable": true },
            "d": { "type": "object" },
        },
        "required": null,
    });

    let once = parameters_of(messy);

    assert_eq!(parameters_of(once.clone()), once);
}

#[test]
fn fills_in_the_root_type_and_properties_an_mcp_tool_omits() {
    for (input, expected) in [
        (json!({}), json!({ "type": "object", "properties": {} })),
        (
            json!({ "type": "object" }),
            json!({ "type": "object", "properties": {} }),
        ),
        (
            json!({ "properties": { "q": { "type": "string" } } }),
            json!({ "type": "object", "properties": { "q": { "type": "string" } } }),
        ),
        (json!(null), json!({ "type": "object", "properties": {} })),
        (json!(true), json!({ "type": "object", "properties": {} })),
    ] {
        assert_eq!(parameters_of(input.clone()), expected, "input {input}");
    }
}

#[test]
fn infers_missing_types_from_the_keywords_that_imply_them() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": {
            "obj": { "properties": { "x": { "type": "string" } } },
            "list": { "items": { "type": "string" } },
            "text": { "format": "uri" },
            "count": { "minimum": 0 },
            "choice": { "enum": ["a", "b"] },
            "level": { "enum": [1, 2] },
            "fixed": { "const": true },
        },
    }));

    let types: Vec<_> = ["obj", "list", "text", "count", "choice", "level", "fixed"]
        .iter()
        .map(|name| parameters["properties"][name]["type"].clone())
        .collect();
    assert_eq!(
        types,
        vec![
            json!("object"),
            json!("array"),
            json!("string"),
            json!("number"),
            json!("string"),
            json!("integer"),
            json!("boolean"),
        ]
    );
}

#[test]
fn leaves_mixed_enums_and_refs_without_a_type() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": {
            "mixed": { "enum": ["a", 1] },
            "reference": { "$ref": "#/$defs/x" },
            "union": { "oneOf": [{ "type": "string" }, { "type": "null" }] },
        },
    }));

    assert!(parameters["properties"]["mixed"].get("type").is_none());
    assert!(parameters["properties"]["reference"].get("type").is_none());
    assert!(parameters["properties"]["union"].get("type").is_none());
    assert!(parameters["properties"]["mixed"].get("anyOf").is_none());
}

#[test]
fn gives_nested_objects_and_arrays_what_the_api_requires() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": {
            "opts": { "type": "object", "additionalProperties": { "type": "string" } },
            "list": { "type": "array" },
            "nested": { "type": "array", "items": { "type": "object" } },
        },
    }));

    assert_eq!(parameters["properties"]["opts"]["properties"], json!({}));
    assert_eq!(
        parameters["properties"]["opts"]["additionalProperties"],
        json!({ "type": "string" })
    );
    assert_eq!(
        parameters["properties"]["list"]["items"],
        any_value_schema()
    );
    assert_eq!(
        parameters["properties"]["nested"]["items"],
        json!({ "type": "object", "properties": {} })
    );
}

#[test]
fn an_unconstrained_property_accepts_any_value_but_keeps_its_description() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": { "payload": { "description": "anything" } },
    }));

    assert_eq!(
        parameters["properties"]["payload"],
        json!({ "description": "anything", "anyOf": any_value_union() })
    );
}

#[test]
fn rewrites_nullable_into_a_null_type_member() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": {
            "a": { "type": "string", "nullable": true },
            "b": { "type": ["string", "integer"], "nullable": true },
            "c": { "type": "string", "nullable": false },
            "d": { "type": "string", "nullable": true, "enum": ["x"] },
        },
    }));

    let properties = &parameters["properties"];
    assert_eq!(properties["a"], json!({ "type": ["string", "null"] }));
    assert_eq!(
        properties["b"],
        json!({ "type": ["string", "integer", "null"] })
    );
    assert_eq!(properties["c"], json!({ "type": "string" }));
    assert_eq!(properties["d"]["type"], json!(["string", "null"]));
}

#[test]
fn drops_a_null_required_list() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": { "a": { "type": "string" } },
        "required": null,
    }));

    assert!(parameters.get("required").is_none());
}

#[test]
fn normalizes_subschemas_everywhere_they_can_appear() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": {
            "u": { "anyOf": [{ "type": "object" }, { "type": "array" }] },
        },
        "$defs": { "d": { "type": "object" } },
        "definitions": { "e": { "type": "array" } },
    }));

    assert_eq!(
        parameters["properties"]["u"]["anyOf"],
        json!([
            { "type": "object", "properties": {} },
            { "type": "array", "items": any_value_schema() },
        ])
    );
    assert_eq!(parameters["$defs"]["d"]["properties"], json!({}));
    assert_eq!(parameters["definitions"]["e"]["items"], any_value_schema());
}

#[test]
fn strict_requires_every_property_to_be_required() {
    assert!(strict_of(json!({
        "type": "object",
        "properties": { "a": { "type": "string" }, "b": { "type": "integer" } },
        "required": ["a", "b"],
        "additionalProperties": false,
    })));
    assert!(!strict_of(json!({
        "type": "object",
        "properties": { "a": { "type": "string" }, "b": { "type": "integer" } },
        "required": ["a"],
        "additionalProperties": false,
    })));
}

#[test]
fn strict_requires_additional_properties_to_be_forbidden() {
    assert!(!strict_of(json!({
        "type": "object",
        "properties": { "a": { "type": "string" } },
        "required": ["a"],
    })));
    assert!(!strict_of(json!({
        "type": "object",
        "properties": { "a": { "type": "string" } },
        "required": ["a"],
        "additionalProperties": true,
    })));
}

#[test]
fn strict_checks_nested_objects_and_arrays() {
    let nested_ok = json!({
        "type": "object",
        "properties": {
            "inner": {
                "type": "object",
                "properties": { "x": { "type": "string", "enum": ["a"] } },
                "required": ["x"],
                "additionalProperties": false,
            },
            "list": { "type": "array", "items": { "type": "number" } },
        },
        "required": ["inner", "list"],
        "additionalProperties": false,
    });
    assert!(strict_of(nested_ok));

    let nested_open = json!({
        "type": "object",
        "properties": {
            "inner": {
                "type": "object",
                "properties": { "x": { "type": "string" } },
                "required": ["x"],
            },
        },
        "required": ["inner"],
        "additionalProperties": false,
    });
    assert!(!strict_of(nested_open));
}

#[test]
fn strict_is_off_for_keywords_strict_mode_may_reject() {
    for property in [
        json!({ "type": "string", "default": "x" }),
        json!({ "type": ["string", "null"] }),
        json!({ "$ref": "#/$defs/x" }),
        json!({ "anyOf": [{ "type": "string" }] }),
        json!({ "type": "integer", "minimum": 1 }),
    ] {
        assert!(
            !strict_of(json!({
                "type": "object",
                "properties": { "a": property.clone() },
                "required": ["a"],
                "additionalProperties": false,
            })),
            "property {property}"
        );
    }
}

#[test]
fn a_tool_without_parameters_is_strict_only_with_an_explicit_empty_required_list() {
    // Left non-strict: `additionalProperties` is not ours to add (it would
    // narrow the schema), and strict mode wants `required` spelled out even
    // when it is empty, so a missing key might be rejected.
    assert!(!strict_of(json!({ "type": "object", "properties": {} })));
    assert!(!strict_of(json!({
        "type": "object",
        "properties": {},
        "additionalProperties": false,
    })));
    assert!(strict_of(json!({
        "type": "object",
        "properties": {},
        "required": [],
        "additionalProperties": false,
    })));
}

/// An all-required, closed object schema of `width` string properties.
fn strict_object(width: usize, nested: Option<Value>) -> Value {
    let mut properties = serde_json::Map::new();
    for index in 0..width {
        properties.insert(format!("p{index}"), json!({ "type": "string" }));
    }
    if let Some(nested) = nested {
        properties.insert("nested".to_string(), nested);
    }
    let required: Vec<_> = properties.keys().cloned().collect();
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false,
    })
}

#[test]
fn strict_is_off_beyond_the_size_ceilings() {
    assert!(strict_of(strict_object(MAX_STRICT_PROPERTIES, None)));
    assert!(!strict_of(strict_object(MAX_STRICT_PROPERTIES + 1, None)));

    // Leaf properties count as a level too, so `MAX_STRICT_NESTING - 1`
    // levels of objects is the deepest schema that still qualifies.
    let objects_nested = |levels: usize| {
        (1..levels).fold(strict_object(1, None), |inner, _| {
            strict_object(1, Some(inner))
        })
    };
    assert!(strict_of(objects_nested(MAX_STRICT_NESTING - 1)));
    assert!(!strict_of(objects_nested(MAX_STRICT_NESTING)));
}

/// Minimal validator for the schema subset normalization emits: enough to ask
/// whether a value is still accepted after a node was rewritten.
fn accepts(schema: &Value, value: &Value) -> bool {
    let Some(schema) = schema.as_object() else {
        return false;
    };
    if let Some(Value::Array(members)) = schema.get("anyOf") {
        return members.iter().any(|member| accepts(member, value));
    }
    let kind_matches = |kind: &str| match (kind, value) {
        ("string", Value::String(_))
        | ("boolean", Value::Bool(_))
        | ("null", Value::Null)
        | ("number", Value::Number(_))
        | ("object", Value::Object(_))
        | ("array", Value::Array(_)) => true,
        ("integer", Value::Number(number)) => number.is_i64() || number.is_u64(),
        _ => false,
    };
    let type_ok = match schema.get("type") {
        Some(Value::String(kind)) => kind_matches(kind),
        Some(Value::Array(kinds)) => kinds.iter().filter_map(Value::as_str).any(kind_matches),
        _ => true,
    };
    let items_ok = match (schema.get("items"), value) {
        (Some(items), Value::Array(elements)) => elements.iter().all(|e| accepts(items, e)),
        _ => true,
    };
    type_ok && items_ok
}

#[test]
fn an_unconstrained_property_still_accepts_every_json_value() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": { "payload": {}, "list": { "type": "array" } },
    }));

    for value in [
        json!(null),
        json!("s"),
        json!(1),
        json!(1.5),
        json!(true),
        json!({ "k": [1, null] }),
        json!([1, 2]),
        json!([null, true, { "a": 1 }]),
        json!([["a"], [1, [2]]]),
    ] {
        assert!(
            accepts(&parameters["properties"]["payload"], &value),
            "payload rejects {value}"
        );
        assert!(
            accepts(&parameters["properties"]["list"], &value) == value.is_array(),
            "list mishandles {value}"
        );
    }
}

#[test]
fn an_unconstrained_property_cannot_make_a_tool_strict() {
    assert!(!strict_of(json!({
        "type": "object",
        "properties": { "payload": {} },
        "required": ["payload"],
        "additionalProperties": false,
    })));
}

#[test]
fn nullable_survives_type_inference() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": {
            "o": { "properties": { "x": { "type": "string" } }, "nullable": true },
            "s": { "maxLength": 5, "nullable": true },
        },
    }));

    assert_eq!(
        parameters["properties"]["o"]["type"],
        json!(["object", "null"])
    );
    assert_eq!(
        parameters["properties"]["s"]["type"],
        json!(["string", "null"])
    );
}

#[test]
fn a_declared_union_is_not_narrowed_by_a_sibling_keyword() {
    let parameters = parameters_of(json!({
        "type": "object",
        "properties": {
            "a": { "anyOf": [{ "type": "string" }, { "type": "null" }], "maxLength": 100 },
            "b": { "oneOf": [{ "type": "string" }, { "type": "null" }], "minItems": 1 },
        },
    }));

    for name in ["a", "b"] {
        assert!(
            parameters["properties"][name].get("type").is_none(),
            "{name}"
        );
    }
}
