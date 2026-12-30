use super::{Field, Kind, OPERATIONS, Operation, Output};
use crate::vocabulary::KINDS;
use serde_json::{Map, Value, json};

#[derive(serde::Serialize)]
pub(crate) struct CommandSchema {
    pub name: &'static str,
    pub description: &'static str,
    pub input_schema: Map<String, Value>,
}

pub(crate) fn catalog() -> Vec<CommandSchema> {
    OPERATIONS
        .iter()
        .map(|op| CommandSchema {
            name: op.name,
            description: op.description,
            input_schema: op.input_schema(),
        })
        .collect()
}

impl Field {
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
            Records(fields) => json!({"type":"array","items":Self::object_schema(fields)}),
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
        if self.nonempty {
            p["minItems"] = json!(1);
        }
        p["description"] = json!(self.description);
        p
    }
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
    if name == "flow_status" {
        fields["flow_start_event"] = nullable;
    }
    // Receipts recorded before this field existed replay without it.
    if name == "flow_pass_finish" {
        fields["task_revision"] = integer;
    }
    json!({"type":"object","properties":fields,"required":required})
}

fn continuations_schema() -> Value {
    json!({"type":"array","items":{"type":"object","required":["field","offset","total","cursor"],
        "properties":{"field":{"type":"string"},"encoding":{"type":["string","null"]},
            "offset":{"type":"integer"},"total":{"type":"integer"},"cursor":{"type":"string"}}}})
}

fn pass_transition_schema() -> Value {
    let project = json!({"type":"string"});
    let mut flow = flow_schema("flow_status");
    let mut receipt = flow_schema("flow_pass_reserve");
    for record in [&mut flow, &mut receipt] {
        record["properties"]["project"] = project.clone();
        record["required"]
            .as_array_mut()
            .unwrap()
            .push("project".into());
    }
    receipt["properties"]["task_revision"] = json!({"type":"integer"});
    receipt["required"]
        .as_array_mut()
        .unwrap()
        .push("task_revision".into());
    json!({"type":"object","required":["project","flow","receipt"],
        "properties":{"project":project,"flow":flow,"receipt":receipt}})
}

fn listed_link_schema() -> Value {
    let text = json!({"type":"string"});
    let nullable = json!({"type":["string","null"]});
    json!({"type":"object","required":["edge","peer"],"properties":{
        "edge":{"type":"object","required":["source","relation","target"],"properties":{"source":text,"relation":text,"target":text}},
        "peer":{"type":"object","required":["id","title","type","status","archived","ancestor_historical"],
            "properties":{"id":text,"title":{"type":"string","maxLength":crate::limits::PREVIEW_CHARS},"type":text,"status":text,"archived":{"type":"boolean"},
                "ancestor_historical":{"type":"boolean"},"disposition":nullable,"resolution":nullable}}}})
}

fn task_context_schema() -> Value {
    let text = json!({"type":"string"});
    let nullable = json!({"type":["string","null"]});
    let integer = json!({"type":"integer"});
    let flag = json!({"type":"boolean"});
    let task = json!({"type":"object",
    "required":["id","root_id","type","title","status","historical","archived","revision","reason_truncated"],
    "properties":{
        "id":text,"parent":nullable,"root_id":text,"type":{"enum":KINDS},"title":text,
        "status":{"enum":crate::vocabulary::STATUS_VALUES},"historical":flag,"archived":flag,
        "revision":integer,"desc":nullable,"requirements":{"type":["array","null"],"items":text},
        "acceptance":nullable,"assignee":nullable,"next":nullable,"working_revision":nullable,
        "lens":nullable,"verdict":nullable,"revision_reviewed":nullable,"reason":nullable,
        "recorded_at":nullable,"reason_truncated":flag,"continuations":continuations_schema()
    }});
    let status = flow_schema("flow_status");
    let flow = json!({"type":"object","required":["state","revision","budget_root","budget_revision"],
    "properties":{
        "state":text,"revision":integer,"since":nullable,"wait":status["properties"]["wait"],
        "checkpoint":nullable,"next":nullable,"outcome":nullable,"budget_root":text,
        "budget_revision":integer,"budget":status["properties"]["budget"],"continuations":continuations_schema()
    }});
    let decisions = json!({"type":"array","items":{"type":"object",
        "required":["id","revision","title","title_truncated","status","archived","ancestor_historical","answer_truncated"],
        "properties":{"id":text,"revision":integer,"title":text,"title_truncated":flag,
            "status":{"enum":crate::vocabulary::STATUS_VALUES},"archived":flag,"ancestor_historical":flag,
            "resolution":nullable,"answer":nullable,"answer_truncated":flag}}});
    let blockers = json!({"type":"array","items":{"type":"object","required":["link","title_truncated"],
        "properties":{"link":listed_link_schema(),"title_truncated":flag}}});
    let findings = json!({"type":"array","items":{"type":"object",
        "required":["id","revision","title","title_truncated","affected","finding_kind","status"],
        "properties":{"id":text,"revision":integer,"title":text,"title_truncated":flag,
            "affected":text,"finding_kind":text,"status":text,"finding_status":nullable,
            "severity":nullable,"blocking":{"type":["boolean","null"]}}}});
    let passes = json!({"type":"array","items":{"type":"object",
        "required":["round","key","key_truncated","assignment","assignment_truncated"],
        "properties":{"round":integer,"key":text,"key_truncated":flag,"assignment":text,"assignment_truncated":flag}}});
    let evidence = json!({"type":"array","items":{"type":"object",
        "required":["task_id","event_id","type","truncated"],
        "properties":{"task_id":text,"event_id":text,"type":text,"recorded_at":nullable,
            "revision":{"type":["integer","null"]},"text":nullable,"evidence":nullable,"artifact_name":nullable,
            "working_revision":nullable,"lens":nullable,"revision_reviewed":nullable,"verdict":nullable,"truncated":flag}}});
    let properties = json!({"project":text,"generation":integer,"task":task,"flow":flow,
        "decisions":decisions,"blockers":blockers,"findings":findings,"open_passes":passes,
        "evidence":evidence,"history_cursor":text,"next_cursor":nullable});
    let required: Vec<_> = properties.as_object().unwrap().keys().collect();
    json!({"type":"object","properties":properties,"required":required})
}

impl Output {
    pub(crate) fn schema(self, name: &str) -> Value {
        use Output::*;
        let fields: &[(&str, &str)] = match self {
            RemovedProject => &[("project", "string"), ("removed", "boolean")],
            Project => &[("project", "string"), ("key", "string")],
            Resolution => &[("registered", "boolean")],
            Projects => &[("projects", "array")],
            Updated => &[("project", "string"), ("updated", "integer")],
            Deletion => &[
                ("project", "string"),
                ("dry_run", "boolean"),
                ("tasks", "integer"),
                ("artifacts", "integer"),
                ("versions", "integer"),
                ("snapshot", "string"),
                ("cleanup_pending", "boolean"),
            ],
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
                ("project", "string"),
                ("type", "string"),
                ("archived", "boolean"),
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
            PassTransition => return pass_transition_schema(),
            TaskContext => return task_context_schema(),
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
            TextPage if name == "task_read" => &[
                ("text", "string"),
                ("eof", "boolean"),
                ("project", "string"),
                ("task_id", "string"),
                ("offset", "integer"),
                ("total", "integer"),
            ],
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
            Resolution => {
                props.insert("root".into(), json!({"type":["string","null"]}));
                &["registered", "root"]
            }
            Projects if name == "task_projects" => &["projects", "unavailable"],
            Projects => &["projects"],
            Updated => &["project", "updated"],
            Deletion => &[
                "project",
                "dry_run",
                "tasks",
                "artifacts",
                "versions",
                "cleanup_pending",
            ],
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
                "flow_states",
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
            Items if matches!(name, "task_list" | "task_decisions" | "flow_list") => {
                &["items", "unavailable"]
            }
            Items => &["items"],
            Tags => {
                props.get_mut("items").unwrap()["items"] = json!({"type":"object","required":["tag","count"],"properties":{"tag":{"type":"string"},"count":{"type":"integer","minimum":1}}});
                &["items", "unavailable"]
            }
            Matches => &["items", "partial", "unavailable_count", "next_cursor"],
            Timeline => &["items", "unavailable", "next_cursor"],
            Events => &["events"],
            Log => &["event_id", "task_id", "event", "revision"],
            Flow | PassTransition | TaskContext => unreachable!(),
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
                    props.insert("next_cursor".into(), json!({"type":["string","null"]}));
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
        if matches!(
            name,
            "task_list" | "task_decisions" | "task_projects" | "flow_list"
        ) {
            props.insert("unavailable".into(),json!({"type":"array","items":{"type":"object","required":["project","error"],"properties":{"project":{"type":"string"},"error":{"type":"object"}}}}));
            if matches!(name, "task_list" | "task_decisions") {
                props.insert("next_project".into(), json!({"type":"string"}));
            }
        }
        if name == "task_links" {
            props.get_mut("items").unwrap()["items"] = listed_link_schema();
        }
        if matches!(self, Item) {
            for (name, kind) in [
                ("parent", "string"),
                ("disposition", "string"),
                ("answer", "string"),
                ("chosen_option", "integer"),
                ("answerer", "object"),
                ("resolution", "string"),
            ] {
                props.insert(name.into(), json!({"type":[kind,"null"]}));
            }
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
        let tags = json!({"type":"array","items":{"type":"string"},"maxItems":crate::vocabulary::MAX_TAGS_PER_TASK,"uniqueItems":true});
        if matches!(name, "task_decisions" | "project_status") {
            let key = if name == "task_decisions" {
                "items"
            } else {
                "decisions_open"
            };
            props.get_mut(key).unwrap()["items"] = json!({"type":"object",
                "required":["tags","desc_truncated","answer_truncated","option_previews","options_total"],
                "properties":{"tags":tags,"desc_truncated":{"type":"boolean"},"answer_truncated":{"type":"boolean"},
                "options_total":{"type":"integer","minimum":0},
                "option_previews":{"type":"array","maxItems":crate::limits::LISTED_OPTIONS,"items":{"type":"object","required":["label","truncated"],
                "properties":{"label":{"type":"string","maxLength":crate::limits::PREVIEW_CHARS},"truncated":{"type":"boolean"}}}}}});
        }
        if matches!(name, "task_list" | "project_status") {
            let mut summary = json!({"type":"object","required":["tags","context"],"properties":{
                "tags":tags,"context":{"type":"boolean"},"child_done":{"type":"integer"},"child_total":{"type":"integer"}}});
            if name == "task_list" {
                summary["properties"]["status_history"] = json!({"type":"object",
                    "required":["changes","current","truncated"],"properties":{
                    "changes":{"type":"array","maxItems":crate::limits::LISTED_STATUS_CHANGES,
                        "items":{"type":"object","required":["status","recorded_at"],"properties":{
                            "status":{"enum":crate::vocabulary::STATUS_VALUES},"recorded_at":{"type":["string","null"]}}}},
                    "current":{"type":"boolean"},"truncated":{"type":"boolean"}}});
            }
            props.get_mut("items").unwrap()["items"] = summary.clone();
            if name == "project_status" {
                props.get_mut("priority_items").unwrap()["items"] = summary;
            }
        }
        if name == "task_show" {
            props.insert("tags".into(), tags);
            props.insert(
                "status".into(),
                json!({"enum":crate::vocabulary::STATUS_VALUES}),
            );
            props.insert("needs_input".into(), json!({"type":"boolean"}));
            for field in [
                "next",
                "acceptance",
                "position",
                "working_revision",
                "flow_start_event",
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
                    "required":["tasks","decisions","open_decisions","artifacts"],
                    "properties":{"tasks":total,"decisions":total,"open_decisions":total,"artifacts":total}
                }),
            );
            props.insert("options_total".into(), total);
            props.insert("answered_at".into(), json!({"type":"string"}));
            props.insert("archive".into(),json!({"type":"object","required":["previous_status","disposition"],
                "properties":{"previous_status":text,"disposition":text,"author":{"type":["object","null"]},"recorded_at":{"type":["string","null"]}}}));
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
            let properties = json!({
                "type":{"type":"string"},"field":{"type":"string"},"text":{"type":"string"},"project":{"type":"string"},"task":{"type":"string"},"artifact":{"type":"string"},
                "line":{"type":"integer"},"page":{"type":["integer","null"]},"semantic_only":{"type":"boolean"},"truncated":{"type":"boolean"},
                "ancestors":{"type":"array","items":{"type":"object","required":["id","title"],"properties":{"id":{"type":"string"},"title":{"type":"string"}}}},
                "ancestors_omitted":{"type":"integer","minimum":0},
                "source":{"enum":["stored","linked"]},"flow_state":nullable,"wait_key":nullable,
                "hit":{"type":"string"},"task_id":nullable,"task_title":nullable,"task_status":nullable,"task_disposition":nullable,"task_archived":{"type":["boolean","null"]},"task_type":nullable,"source_label":{"type":"string"},"snippet_truncated_start":{"type":"boolean"},"snippet_truncated_end":{"type":"boolean"},
                "highlights":{"type":"array","description":"Half-open UTF-8 byte ranges relative to snippet.","items":{"type":"object","required":["start_byte","end_byte"],"properties":{"start_byte":{"type":"integer"},"end_byte":{"type":"integer"}}}}
            });
            props.insert("items".into(),json!({"type":"array","items":{"type":"object","required":["type","field","text","hit"],"properties":properties}}));
        }
        json!({"type":"object","properties":props,"required":required})
    }
}

impl Field {
    fn object_schema(fields: &[Field]) -> Value {
        let props: Map<_, _> = fields
            .iter()
            .map(|f| (f.name.into(), f.property()))
            .collect();
        let required = fields
            .iter()
            .filter(|f| f.required)
            .map(|f| f.name)
            .collect::<Vec<_>>();
        let mut input = json!({"type":"object","properties":props,"additionalProperties":false});
        if !required.is_empty() {
            input["required"] = json!(required);
        }
        input
    }
}

impl Operation {
    pub fn input_schema(&self) -> Map<String, Value> {
        let mut input = Field::object_schema(self.fields);
        if self.name == "task_update_bulk" {
            input["anyOf"] = json!([{"required":["add_tags"]},{"required":["remove_tags"]},{"required":["assignee"]},{"required":["status"]}]);
            input["dependentRequired"] = json!({"reason":["status"]});
            input["if"] = json!({"required":["disposition"]});
            input["then"] =
                json!({"required":["status"],"properties":{"status":{"const":"closed"}}});
        }
        if self.has("dry_run") {
            input["if"] = json!({"required":["dry_run"],"properties":{"dry_run":{"const":true}}});
            input["then"] = json!({"properties":{"snapshot":false,"request_key":false}});
        }
        if self.has("all") {
            input["oneOf"] = json!([{"required":["project"]},{"required":["all"],"properties":{"all":{"const":true}}}]);
        }
        if self.name == "artifact_add" {
            input["oneOf"] = json!([{"required":["file"]},{"required":["bytes_base64"]}]);
            input["anyOf"] =
                json!([{"required":["file"]},{"required":["name"]},{"required":["filename"]}]);
        }
        super::into_arguments(input)
    }
}
