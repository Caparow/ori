mod definition;
pub(crate) use definition::{
    Effect, Field, Form, Handler, Kind, Operation, Output, into_arguments,
};
mod fields;
mod registry;
mod schema;
mod validate;
use anyhow::{Context, Result};
pub(crate) use registry::OPERATIONS;
pub(crate) use schema::catalog;
#[cfg(test)]
use serde_json::{Value, json};

pub(crate) fn lookup(name: &str) -> Result<&'static Operation> {
    OPERATIONS
        .iter()
        .find(|op| op.name == name)
        .with_context(|| format!("not_found: unknown operation {name}; use ori mcp tools"))
}
impl Operation {
    pub fn cli(&self) -> String {
        self.path.join(" ").replace('_', "-")
    }
    pub fn field(&self, key: &str) -> Option<&Field> {
        self.fields.iter().find(|f| f.name == key)
    }
    pub fn has(&self, key: &str) -> bool {
        self.field(key).is_some()
    }
    pub fn potentially_destructive(&self) -> bool {
        match self.effect {
            Effect::Read | Effect::Staging | Effect::Registration => false,
            Effect::Transfer => true,
            Effect::Mutation => !matches!(
                self.name,
                "task_add" | "task_note" | "task_log" | "task_link" | "flow_pass_reserve"
            ),
        }
    }
}

#[test]
fn schema_and_validation_agree_on_empty_arrays() -> Result<()> {
    for op in OPERATIONS {
        for field in op
            .fields
            .iter()
            .filter(|f| matches!(f.kind, Kind::List | Kind::EnumList(_) | Kind::Records(_)))
        {
            let args = into_arguments(json!({(field.name):[]}));
            let message = op.validate(&args).err().map(|e| e.to_string());
            let expected = match (op.name, field.name) {
                (_, "options" | "tags" | "project_order" | "groups")
                | ("task_history", "status") => None,
                (_, "targets") => Some("targets must contain at least one task".to_string()),
                _ => Some(format!("{} must not be empty", field.name)),
            };
            let property = &op.input_schema()["properties"][field.name];
            assert_eq!(
                property["minItems"].as_u64(),
                expected.as_ref().map(|_| 1),
                "{} {}",
                op.name,
                field.name
            );
            assert!(property.get("maxItems").is_none());
            if let Some(expected) = expected {
                assert_eq!(
                    message.as_deref(),
                    Some(expected.as_str()),
                    "{} {}",
                    op.name,
                    field.name
                );
            } else {
                assert!(
                    message
                        .as_deref()
                        .is_none_or(|text| !text.contains("must not be empty"))
                );
            }
        }
    }
    Ok(())
}

#[test]
fn task_update_validates_nullable_verdict() -> Result<()> {
    let op = lookup("task_update")?;
    let mut args =
        json!({"project":"/project","task":"A","author":{"kind":"owner"},"verdict":"bogus"});
    let error = op.validate(args.as_object().unwrap()).unwrap_err();
    assert_eq!(
        error.to_string(),
        "invalid verdict: expected pass, fail, changes_requested, blocked"
    );
    args["verdict"] = Value::Null;
    op.validate(args.as_object().unwrap())
}

#[test]
fn interleave_requires_open_decisions_of_all_projects() -> Result<()> {
    let op = lookup("task_decisions")?;
    let check = |args: Value| op.validate(args.as_object().unwrap());
    check(json!({"all":true,"state":"open","interleave":true,"text":"x","limit":5}))?;
    check(json!({"project":"/project","interleave":false}))?;
    for args in [
        json!({"project":"/project","state":"open","interleave":true}),
        json!({"all":true,"interleave":true}),
        json!({"all":true,"state":"any","interleave":true}),
        json!({"all":true,"state":"open","interleave":true,"task":"A"}),
    ] {
        assert_eq!(
            check(args).unwrap_err().to_string(),
            "interleave requires all=true and state=open, without task"
        );
    }
    Ok(())
}

#[test]
fn artifact_version_paging_requires_versions() -> Result<()> {
    let op = lookup("artifact_show")?;
    for (field, value) in [("limit", json!(5)), ("cursor", json!("token"))] {
        let mut args = json!({"project":"/project","name":"Report",field:value});
        for versions in [None, Some(false)] {
            if let Some(versions) = versions {
                args["versions"] = versions.into();
            }
            let error = op.validate(args.as_object().unwrap()).unwrap_err();
            assert_eq!(error.to_string(), format!("{field} requires versions=true"));
        }
        args["versions"] = true.into();
        op.validate(args.as_object().unwrap())?;
    }
    Ok(())
}

#[test]
fn pass_finish_receipts_without_a_task_revision_match_the_output_schema() {
    let schema = Output::Flow.schema("flow_pass_finish");
    assert_eq!(schema["properties"]["task_revision"]["type"], "integer");
    assert!(
        !schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("task_revision"))
    );
}

#[test]
fn project_status_output_schema_declares_the_more_flags_and_reviews() {
    let schema = Output::Dashboard.schema("project_status");
    for flag in [
        "reviews",
        "blocked",
        "in_progress",
        "needs_input",
        "decisions_open",
    ] {
        assert_eq!(
            schema["properties"]["more"]["properties"][flag]["type"], "boolean",
            "{flag}"
        );
    }
    assert!(
        schema["required"]
            .as_array()
            .unwrap()
            .contains(&json!("reviews"))
    );
}
