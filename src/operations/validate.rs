use super::{Field, Handler, Kind, Operation};
use crate::vocabulary;
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Map, Value};

/// Fix for a `Path` argument that is not absolute.
const PATH_FIX: &str = "Give an absolute path.";

impl Field {
    fn check(&self, v: &Value) -> Result<()> {
        use Kind::*;
        let text = |s: &Value| s.as_str().is_some_and(|s| !s.trim().is_empty());
        let correct = match self.kind {
            String => v.is_string(),
            Text => text(v),
            Path => v
                .as_str()
                .is_some_and(|p| std::path::Path::new(p).is_absolute()),
            NullableEnum(_) if v.is_null() => true,
            Nullable => v.is_null() || v.is_string(),
            Bool => v.is_boolean(),
            Range(lo, hi) => v.as_u64().is_some_and(|n| (lo..=hi).contains(&n)),
            Enum(values) | NullableEnum(values) => v.as_str().is_some_and(|s| values.contains(&s)),
            List => v.as_array().is_some_and(|a| a.iter().all(text)),
            EnumList(values) => v.as_array().is_some_and(|a| {
                a.iter()
                    .all(|v| v.as_str().is_some_and(|s| values.contains(&s)))
            }),
            Answer => v.as_i64().is_some_and(|n| n > 0) || text(v),
            Author => crate::vocabulary::Author::read(v).is_ok(),
        };
        if !correct {
            match self.kind {
                Enum(values) | NullableEnum(values) | EnumList(values) => {
                    bail!("invalid {}: expected {}", self.name, values.join(", "))
                }
                Author => bail!(
                    "author must be {{\"kind\":\"owner\"}} or {{\"kind\":\"agent\",\"agent\":\"…\",\"session\":\"…\"}}"
                ),
                Range(lo, hi) => bail!("{} must be in {lo}..={hi}", self.name),
                Path => {
                    return Err(crate::error::OriError::invalid_input(
                        format!("invalid {}: {}", self.name, self.description),
                        PATH_FIX,
                    )
                    .into());
                }
                _ => bail!("invalid {}: {}", self.name, self.description),
            }
        }
        Ok(())
    }
}

impl Operation {
    pub fn validate(&self, args: &Map<String, Value>) -> Result<()> {
        for (k, v) in args {
            let field = self
                .field(k)
                .with_context(|| format!("unknown field {k}"))?;
            field.check(v)?;
            if field.nonempty && v.as_array().is_some_and(Vec::is_empty) {
                if k == "targets" {
                    bail!("targets must contain at least one task");
                }
                bail!("{k} must not be empty");
            }
        }
        if let Some(f) = self
            .fields
            .iter()
            .find(|f| f.required && !args.contains_key(f.name))
        {
            if matches!(f.kind, Kind::Author) {
                f.check(&Value::Null)?;
            }
            bail!("missing {}", f.name);
        }
        if self.has("all") {
            ensure!(
                args.contains_key("project") != (args.get("all") == Some(&Value::Bool(true))),
                "supply a project or all=true"
            );
        }
        ensure!(
            !args.contains_key("groups") || !args.contains_key("event"),
            "choose groups or event"
        );
        if self.handler == Handler::Search {
            vocabulary::search_scope(
                args.get("owner_only") == Some(&Value::Bool(true)),
                args.contains_key("task"),
                args.get("since").and_then(Value::as_str),
                args.get("until").and_then(Value::as_str),
            )?;
        }
        if matches!(self.handler, Handler::Timeline | Handler::Recap) {
            vocabulary::timeline_scope(
                args.get("all") == Some(&Value::Bool(true)),
                args.contains_key("task"),
                args.get("descendants") == Some(&Value::Bool(true)),
            )?;
            vocabulary::timeline_window(
                args.get("since").and_then(Value::as_str),
                args.get("until").and_then(Value::as_str),
            )?;
        }
        if self.has("tag") {
            vocabulary::tag_argument(args, "tag")?;
        }
        if self.name == "artifact_add" {
            ensure!(
                args.contains_key("file") != args.contains_key("bytes_base64"),
                "supply exactly one of file or bytes_base64"
            );
            ensure!(
                args.contains_key("file")
                    || args.contains_key("name")
                    || args.contains_key("filename"),
                "supply name or filename for inline bytes"
            );
        }
        if self.name == "artifact_show" && args.get("versions") != Some(&Value::Bool(true)) {
            for field in ["limit", "cursor"] {
                ensure!(!args.contains_key(field), "{field} requires versions=true");
            }
        }
        if args.contains_key("project_order") {
            ensure!(
                args.get("all") == Some(&Value::Bool(true))
                    && args.get("interleave") != Some(&Value::Bool(true)),
                "project_order requires all=true without interleave"
            );
        }
        if args.get("interleave") == Some(&Value::Bool(true)) {
            ensure!(
                args.get("all") == Some(&Value::Bool(true))
                    && args.get("state").is_some_and(|state| state == "open")
                    && !args.contains_key("task"),
                "interleave requires all=true and state=open, without task"
            );
        }
        if self.handler == Handler::TaskTags {
            vocabulary::tag_scope(args)?;
        }
        if self.name == "task_update" {
            vocabulary::tag_edit(args)?;
        }
        if self.name == "task_list" {
            vocabulary::task_filters(args)?;
        }
        if self.name == "task_move" {
            ensure!(
                args.get("root") != Some(&Value::Bool(true)) || !args.contains_key("parent"),
                "choose root or parent"
            );
        }
        if self.name == "task_decisions" {
            ensure!(
                args.get("direct") != Some(&Value::Bool(true)) || args.contains_key("task"),
                "direct requires task"
            );
        }
        if self.name == "task_add" {
            let kind = args["type"].as_str().expect("validated task type");
            vocabulary::task_creation(args, kind)?;
            vocabulary::tag_argument(args, "tags")?;
        }
        Ok(())
    }
}
