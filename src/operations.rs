mod fields;
mod registry;
use anyhow::{Context, Result, bail, ensure};
pub(crate) use fields::{FLOW_STATES, STATUS_VALUES};
pub(crate) use registry::OPERATIONS;
use serde_json::{Map, Value, json};

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct CommandSchema {
    pub name: String,
    pub description: Option<String>,
    pub input_schema: Map<String, Value>,
}

pub(crate) fn into_arguments(value: Value) -> Map<String, Value> {
    let Value::Object(args) = value else {
        unreachable!("object arguments")
    };
    args
}

pub(crate) fn catalog() -> Vec<CommandSchema> {
    OPERATIONS
        .iter()
        .map(|op| CommandSchema {
            name: op.name.into(),
            description: Some(op.description.into()),
            input_schema: op.input_schema(),
        })
        .collect()
}

pub(crate) const LIST_LIMIT_MAX: u64 = 200;
pub(crate) const TASK_LIMIT_MAX: u64 = 256;
pub(crate) const DASH_LIMIT_MAX: u64 = 100;
pub(crate) const CONTEXT_MAX: u64 = 256;
pub(crate) const ARTIFACT_CHUNK_MAX: u64 = 256 * 1024;
pub(crate) const READ_LIMIT_MAX: u64 = 65_536;

pub(crate) const KINDS: [&str; 7] = [
    "task",
    "milestone",
    "pull_request",
    "sub_task",
    "defect",
    "backlog_item",
    "decision",
];

pub fn valid_address_label(label: &str) -> bool {
    label.len() <= 255
        && label
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric)
        && label
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

pub(crate) const RELATIONS: [&str; 3] = ["duplicate", "block", "relate"];
/// Fix for a `Path` argument that is not absolute.
const PATH_FIX: &str = "Give an absolute path.";

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Effect {
    Read,
    Staging,
    Mutation,
    Transfer,
    Registration,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Handler {
    Register,
    Unregister,
    Projects,
    Status,
    Timeline,
    Recap,
    Tasks,
    TaskTags,
    Decisions,
    Move,
    TaskRead,
    Search,
    SearchRead,
    Work,
    Flow,
    Flows,
    Artifact,
    ArtifactTransfer,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Form {
    Flag,
    Positional,
    Repeat,
    EnumFlags,
    File,
    AuthorFlags,
    Rest,
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    String,
    Text,
    Path,
    Nullable,
    NullableEnum(&'static [&'static str]),
    Range(u64, u64),
    Bool,
    List,
    EnumList(&'static [&'static str]),
    Author,
    Answer,
    Enum(&'static [&'static str]),
}

#[derive(Clone, Copy)]
pub(crate) struct Field {
    pub name: &'static str,
    pub description: &'static str,
    pub kind: Kind,
    pub required: bool,
    pub cli: Form,
}
impl Field {
    const fn optional(mut self) -> Self {
        self.required = false;
        self
    }
    const fn change(mut self) -> Self {
        self.kind = match self.kind {
            Kind::Enum(values) => Kind::NullableEnum(values),
            _ => Kind::Nullable,
        };
        self.optional()
    }
    const fn form(mut self, form: Form) -> Self {
        self.cli = form;
        self
    }
    const fn filter(mut self) -> Self {
        self.kind = match self.kind {
            Kind::Enum(values) => Kind::EnumList(values),
            Kind::Nullable | Kind::Text => Kind::List,
            _ => self.kind,
        };
        if matches!(self.kind, Kind::List | Kind::EnumList(_)) {
            self.cli = Form::Repeat;
        }
        self.optional()
    }
    pub fn flag(&self) -> String {
        let key = if matches!(
            self.name,
            "options" | "targets" | "tags" | "add_tags" | "remove_tags"
        ) {
            self.name.strip_suffix('s').unwrap_or(self.name)
        } else {
            self.name
        };
        format!("--{}", key.replace('_', "-"))
    }
    pub fn enum_flags(&self) -> impl Iterator<Item = (&'static str, String)> {
        let values = match (self.cli, self.kind) {
            (Form::EnumFlags, Kind::Enum(v)) => v,
            _ => &[],
        };
        values.iter().map(move |&v| {
            (
                v,
                if self.name == "relation" {
                    format!("--{v}s")
                } else {
                    format!("--{v}")
                },
            )
        })
    }
    fn property(&self) -> Value {
        use Kind::*;
        let mut p = match self.kind {
            String => json!({"type":"string"}),
            Text | Path => json!({"type":"string","minLength":1}),
            NullableEnum(values) => {
                json!({"anyOf":[{"enum":values},{"type":"null"}]})
            }
            Nullable => json!({"type":["string","null"]}),
            Bool => json!({"type":"boolean"}),
            Range(min, max) => json!({"type":"integer","minimum":min,"maximum":max}),
            List => json!({"type":"array","items":{"type":"string"}}),
            EnumList(v) => json!({"type":"array","items":{"enum":v}}),
            Enum(v) => json!({"enum":v}),
            Answer => {
                json!({"oneOf":[{"type":"integer","minimum":1,"maximum":i64::MAX},{"type":"string","minLength":1}]})
            }
            Author => json!({"oneOf":[
                {"const":{"kind":"owner"}},
                {"type":"object","properties":{"kind":{"const":"agent"},"agent":{"type":"string","minLength":1},"session":{"type":"string","minLength":1}},"required":["kind","agent","session"],"additionalProperties":false}
            ]}),
        };
        if matches!(self.name, "targets" | "tag" | "add_tags" | "remove_tags") {
            p["minItems"] = json!(1);
        }
        p["description"] = json!(self.description);
        p
    }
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
#[derive(Clone, Copy, Debug)]
pub(crate) enum Output {
    Project,
    RemovedProject,
    Projects,
    Dashboard,
    Item,
    Detail,
    Items,
    Tags,
    Events,
    Timeline,
    Log,
    Flow,
    Upload,
    Artifact,
    Bytes,
    TextPage,
    Matches,
}
fn flow_schema(name: &str) -> Value {
    let text = json!({"type":"string"});
    let integer = json!({"type":"integer"});
    let nullable = json!({"type":["string","null"]});
    let mut fields = json!({"task_id":text});
    let totals = json!({"adopted":integer,"used":integer,"cap":{"type":["integer","null"]},"deadline":nullable});
    let mut state = false;
    match name {
        "flow_pass_assert_idle" => fields["idle"] = json!({"const":true}),
        "flow_budget_adopt" | "flow_pass_reserve" | "flow_pass_finish" => {
            fields["revision"] = integer.clone();
            fields["receipt"] = text.clone();
            fields["key"] = if name == "flow_budget_adopt" {
                json!({"type":"null"})
            } else {
                text.clone()
            };
            fields
                .as_object_mut()
                .unwrap()
                .extend(totals.as_object().unwrap().clone());
        }
        _ => {
            state = true;
            fields["state"] = text.clone();
            fields["revision"] = integer.clone();
            fields["open_passes"] = json!({"type":"array","items":{"type":"object",
                "required":["key","round","assignment"],"properties":{"key":text,"round":integer,"assignment":text}}});
            fields["wait"] = json!({"type":["object","null"],"required":["reason","key"],
                "properties":{"reason":text,"key":nullable}});
            for field in ["checkpoint", "next", "outcome"] {
                fields[field] = nullable.clone();
            }
            if name == "flow_status" {
                fields["budget_revision"] = integer.clone();
                let mut budget = totals;
                budget["open"] = integer.clone();
                fields["budget"] = json!({"type":["object","null"],"required":["adopted","used","cap","deadline","open"],"properties":budget});
                fields["since"] = nullable.clone();
            } else {
                fields["previous_state"] = text.clone();
            }
        }
    }
    let required: Vec<_> = fields.as_object().unwrap().keys().cloned().collect();
    if state {
        fields["previous_state"] = text;
        fields["continuations"] = continuations_schema();
    }
    // Receipts recorded before this field existed replay without it.
    if name == "flow_pass_finish" {
        fields["task_revision"] = integer;
    }
    json!({"type":"object","properties":fields,"required":required})
}

fn continuations_schema() -> Value {
    json!({"type":"array","items":{"type":"object","required":["field","cursor"],"properties":{"field":{"type":"string"},"cursor":{"type":"string"}}}})
}

impl Output {
    pub(crate) fn schema(self, name: &str) -> Value {
        use Output::*;
        let fields: &[(&str, &str)] = match self {
            RemovedProject => &[("project", "string"), ("removed", "boolean")],
            Project => &[("project", "string"), ("key", "string")],
            Projects => &[("projects", "array")],
            Dashboard => &[
                ("counts", "object"),
                ("counts_complete", "boolean"),
                ("more", "object"),
                ("decisions_open", "array"),
                ("blocked", "array"),
                ("in_progress", "array"),
                ("needs_input", "array"),
                ("recent", "array"),
                ("priority_items", "array"),
                ("project", "string"),
                ("key", "string"),
                ("generation", "integer"),
                ("flow_states", "object"),
                ("items", "array"),
                ("projects", "array"),
            ],
            Item => &[
                ("id", "string"),
                ("title", "string"),
                ("status", "string"),
                ("revision", "integer"),
            ],
            Detail => &[
                ("id", "string"),
                ("title", "string"),
                ("revision", "integer"),
                ("continuations", "array"),
            ],
            Items => &[("items", "array")],
            Tags => &[("items", "array"), ("unavailable", "array")],
            Timeline => &[("items", "array"), ("unavailable", "array")],
            Events => &[("events", "array")],
            Log => &[
                ("event", "object"),
                ("event_id", "string"),
                ("task_id", "string"),
                ("revision", "integer"),
            ],
            Flow => return flow_schema(name),
            Upload => &[("upload", "string"), ("next_offset", "integer")],
            Artifact => &[
                ("name", "string"),
                ("revision", "integer"),
                ("location", "string"),
                ("path", "string"),
                ("storage_key", "string"),
                ("url", "string"),
                ("task_id", "string"),
            ],
            Bytes => &[
                ("bytes_base64", "string"),
                ("next_offset", "integer"),
                ("size", "integer"),
                ("sha256", "string"),
                ("offset", "integer"),
                ("eof", "boolean"),
            ],
            TextPage if name == "task_read" => &[("text", "string"), ("eof", "boolean")],
            TextPage => &[
                ("text", "string"),
                ("offset", "integer"),
                ("total_bytes", "integer"),
            ],
            Matches => &[
                ("items", "array"),
                ("partial", "boolean"),
                ("unavailable_count", "integer"),
                ("coverage", "array"),
                ("lexical_matches", "integer"),
            ],
        };
        let mut props: Map<_, _> = fields
            .iter()
            .map(|&(k, t)| (k.into(), json!({"type":t})))
            .collect();
        let required: &[&str] = match self {
            RemovedProject => &["project", "removed"],
            Project => &["key", "project"],
            Projects => &["projects"],
            Dashboard => &[
                "counts",
                "counts_complete",
                "more",
                "decisions_open",
                "blocked",
                "in_progress",
                "needs_input",
                "reviews",
                "recent",
                "priority_items",
                "last_activity_at",
                "items",
                "projects",
                "next_cursor",
            ],
            Detail if name == "task_show" => &[
                "id",
                "title",
                "status",
                "revision",
                "ancestors",
                "ancestors_omitted",
                "branch_counts",
                "tags",
            ],
            Item | Detail => &["id", "title", "status", "revision"],
            Items => &["items"],
            Tags => {
                props.get_mut("items").unwrap()["items"] = json!({"type":"object","required":["tag","count"],"properties":{"tag":{"type":"string"},"count":{"type":"integer","minimum":1}}});
                &["items", "unavailable"]
            }
            Matches => &["items", "partial", "unavailable_count", "next_cursor"],
            Timeline => &["items", "unavailable", "next_cursor"],
            Events => &["events"],
            Log => &["event_id", "task_id", "event", "revision"],
            Flow => unreachable!(),
            Upload => &["upload", "next_offset"],
            Artifact => {
                props.insert("source".into(), json!({"enum":["stored","linked"]}));
                props.insert("size".into(), json!({"type":["integer","null"]}));
                props.insert("sha256".into(), json!({"type":["string","null"]}));
                if name == "artifact_show" {
                    props.insert(
                        "versions".into(),
                        json!({"type":"array","items":{"type":"object",
                        "required":["revision","size","sha256","source","author","recorded_at"]}}),
                    );
                    props.insert("more".into(), json!({"type":"boolean"}));
                }
                if name == "artifact_remove" {
                    props.insert("retired_revision".into(), json!({"type":"integer"}));
                    &[
                        "name",
                        "revision",
                        "source",
                        "location",
                        "path",
                        "size",
                        "sha256",
                        "retired_revision",
                    ]
                } else {
                    &[
                        "name", "revision", "source", "location", "path", "size", "sha256",
                    ]
                }
            }
            Bytes => &[
                "bytes_base64",
                "offset",
                "eof",
                "next_offset",
                "size",
                "sha256",
            ],
            TextPage if name == "task_read" => &["text", "eof", "next_cursor"],
            TextPage => {
                props.insert("next_offset".into(), json!({"type":["integer","null"]}));
                &["text", "offset", "total_bytes", "next_offset"]
            }
        };
        if matches!(self, Dashboard | Items | Events | Timeline | Matches) || name == "task_read" {
            props.insert("next_cursor".into(), json!({"type":["string","null"]}));
        }
        if matches!(self, Timeline) {
            props.get_mut("items").unwrap()["items"] =
                json!({"type":"object","properties":{"author":{"type":"object"}}});
        }
        if matches!(self, Dashboard) {
            let flags = [
                "reviews",
                "blocked",
                "in_progress",
                "needs_input",
                "decisions_open",
            ];
            let properties: Map<_, _> = flags
                .iter()
                .map(|k| (k.to_string(), json!({"type":"boolean"})))
                .collect();
            props.insert(
                "more".into(),
                json!({"type":"object","properties":properties,"required":flags}),
            );
            props.insert(
                "reviews".into(),
                json!({"type":"array","items":{"type":"object"}}),
            );
            props.insert("last_activity_at".into(), json!({"type":["string","null"]}));
        }
        if name == "task_move" {
            let keys = [
                "source_project",
                "source_id",
                "destination_project",
                "destination_id",
            ];
            let mapping: Map<_, _> = keys
                .iter()
                .map(|k| (k.to_string(), json!({"type":"string"})))
                .collect();
            props.insert("mapping".into(),json!({"type":"array","items":{"type":"object","properties":mapping,"required":keys}}));
        }
        let tags =
            json!({"type":"array","items":{"type":"string"},"maxItems":16,"uniqueItems":true});
        if matches!(name, "task_list" | "task_decisions") {
            props.get_mut("items").unwrap()["items"] =
                json!({"type":"object","required":["tags"],"properties":{"tags":tags}});
        }
        if name == "task_show" {
            props.insert("tags".into(), tags);
            props.insert("status".into(), json!({"enum":fields::STATUS_VALUES}));
            props.insert("needs_input".into(), json!({"type":"boolean"}));
            for field in [
                "next",
                "acceptance",
                "position",
                "working_revision",
                "desc",
                "lens",
                "verdict",
                "revision_reviewed",
            ] {
                props.insert(field.into(), json!({"type":["string","null"]}));
            }
            for field in ["parent_title", "updated_at"] {
                props.insert(field.into(), json!({"type":["string","null"]}));
            }
            let text = json!({"type":"string"});
            let reference = json!({"type":"object","required":["id","title"],"properties":{"id":text,"title":text}});
            props.insert("root".into(), reference.clone());
            props.insert(
                "ancestors".into(),
                json!({"type":"array","items":reference}),
            );
            props.insert(
                "ancestors_omitted".into(),
                json!({"type":"integer","minimum":0}),
            );
            props.insert("created_at".into(), json!({"type":["string","null"]}));
            props.insert("pending_decision".into(),json!({"type":["object","null"],"properties":{"id":text,"title":text,"asker":{"type":["object","null"]},"created_at":{"type":["string","null"]}}}));
            let total = json!({"type":"integer","minimum":0});
            props.insert(
                "branch_counts".into(),
                json!({
                    "type":"object","description":"Task and descendants.",
                    "required":["decisions","open_decisions","artifacts"],
                    "properties":{"decisions":total,"open_decisions":total,"artifacts":total}
                }),
            );
            let count_fields = [
                "children",
                "decisions",
                "notes",
                "logs",
                "artifacts",
                "links",
            ];
            let counts = count_fields
                .into_iter()
                .map(|name| (name.to_owned(), json!({"type":"integer","minimum":0})))
                .collect::<serde_json::Map<_, _>>();
            props.insert(
                "counts".into(),
                json!({"type":"object","required":count_fields,"properties":counts}),
            );
            props.insert("type".into(), json!({"enum":KINDS}));
            props.insert("author".into(), json!({"type":"object"}));
            props.insert(
                "options".into(),
                json!({"type":"array","items":{"type":"string"}}),
            );
            props.insert("resolution".into(), json!({"enum":["open","answered"]}));
            for (field, kinds) in [
                ("parent", json!(["string", "null"])),
                ("answer", json!(["string", "null"])),
                ("chosen_option", json!(["integer", "null"])),
                ("answerer", json!(["object", "null"])),
                ("reason", json!(["string", "null"])),
                ("severity", json!(["string", "null"])),
                ("finding_status", json!(["string", "null"])),
            ] {
                props.insert(field.into(), json!({"type":kinds}));
            }
        }
        if name == "task_show" {
            props.insert("continuations".into(), continuations_schema());
            props.insert(
                "requirements".into(),
                json!({"type":"array","items":{"type":"string"}}),
            );
            props.insert("free_response".into(), json!({"type":"boolean"}));
        }
        if name == "search_query" {
            let nullable = json!({"type":["string","null"]});
            props.insert("items".into(),json!({"type":"array","items":{"type":"object","required":["type","field","text","hit"],"properties":{
                "type":{"type":"string"},"field":{"type":"string"},"text":{"type":"string"},"project":{"type":"string"},"task":{"type":"string"},"artifact":{"type":"string"},
                "line":{"type":"integer"},"page":{"type":["integer","null"]},"semantic_only":{"type":"boolean"},"truncated":{"type":"boolean"},
                "flow_state":nullable,"wait_key":nullable,
                "hit":{"type":"string"},"task_id":nullable,"task_title":nullable,"task_status":nullable,"task_archived":{"type":["boolean","null"]},"task_type":nullable,"source_label":{"type":"string"},"snippet_truncated_start":{"type":"boolean"},"snippet_truncated_end":{"type":"boolean"},
                "highlights":{"type":"array","description":"Half-open UTF-8 byte ranges relative to snippet.","items":{"type":"object","required":["start_byte","end_byte"],"properties":{"start_byte":{"type":"integer"},"end_byte":{"type":"integer"}}}}
            }}}));
        }
        json!({"type":"object","properties":props,"required":required})
    }
}
pub(crate) struct Operation {
    pub name: &'static str,
    pub path: &'static [&'static str],
    pub description: &'static str,
    pub fields: &'static [Field],
    pub effect: Effect,
    pub handler: Handler,
    pub(crate) result: Output,
}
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
    pub fn input_schema(&self) -> Map<String, Value> {
        let props: Map<_, _> = self
            .fields
            .iter()
            .map(|f| {
                let mut property = f.property();
                if matches!(
                    self.handler,
                    Handler::Search | Handler::Timeline | Handler::Recap
                ) && matches!(f.cli, Form::Repeat)
                {
                    property["minItems"] = json!(1);
                }
                (f.name.into(), property)
            })
            .collect();
        let required = self
            .fields
            .iter()
            .filter(|f| f.required)
            .map(|f| f.name)
            .collect::<Vec<_>>();
        let mut input = json!({"type":"object","properties":props,"additionalProperties":false});
        if !required.is_empty() {
            input["required"] = json!(required);
        }
        if self.has("all") {
            input["oneOf"] = json!([{"required":["project"]},{"required":["all"],"properties":{"all":{"const":true}}}]);
        }
        if self.name == "artifact_add" {
            input["oneOf"] = json!([{"required":["file"]},{"required":["bytes_base64"]}]);
            input["anyOf"] =
                json!([{"required":["file"]},{"required":["name"]},{"required":["filename"]}]);
        }
        let Value::Object(schema) = input else {
            unreachable!("operation input schema must be an object")
        };
        schema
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
    pub fn validate(&self, args: &Map<String, Value>) -> Result<()> {
        for (k, v) in args {
            let field = self
                .field(k)
                .with_context(|| format!("unknown field {k}"))?;
            field.check(v)?;
            if matches!(
                self.handler,
                Handler::Search | Handler::Timeline | Handler::Recap
            ) || matches!(k.as_str(), "tag" | "add_tags" | "remove_tags")
            {
                ensure!(
                    !v.as_array().is_some_and(Vec::is_empty),
                    "{k} must not be empty"
                );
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
        if self.handler == Handler::Search {
            ensure!(
                args.get("owner_only") != Some(&Value::Bool(true)) || args.contains_key("task"),
                "owner_only requires task"
            );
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
        if self.has("targets") {
            ensure!(
                args["targets"]
                    .as_array()
                    .is_some_and(|targets| !targets.is_empty()),
                "targets must contain at least one task"
            );
        }
        if self.handler == Handler::TaskTags && args.contains_key("view") {
            ensure!(
                !args.contains_key("active_only") && !args.contains_key("archived"),
                "view cannot be combined with active_only or archived"
            );
        }
        if self.name == "task_update" {
            ensure!(
                !args.contains_key("tags")
                    || (!args.contains_key("add_tags") && !args.contains_key("remove_tags")),
                "tags cannot be combined with add_tags or remove_tags"
            );
            if let (Some(add), Some(remove)) = (args.get("add_tags"), args.get("remove_tags")) {
                let normalize = |value: &Value| {
                    let tags: Vec<String> = serde_json::from_value(value.clone())?;
                    crate::vocabulary::normalize_tags(&tags)
                };
                let added = normalize(add)?;
                let removed = normalize(remove)?;
                ensure!(
                    added.iter().all(|tag| removed.binary_search(tag).is_err()),
                    "add_tags and remove_tags must not overlap"
                );
            }
        }
        if self.name == "task_list" {
            ensure!(
                ["task", "parent", "root"]
                    .iter()
                    .filter(|k| args.get(**k).is_some_and(|v| v != false))
                    .count()
                    <= 1,
                "choose task, parent or root"
            );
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
        if self.name == "task_add" && args["type"] != "decision" {
            ensure!(!args.contains_key("options"), "options require a decision");
        }
        Ok(())
    }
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
