use super::{ArgumentMapping, CHOICE_HINT, Editor, Field, FieldKind, Focus, Form, LINK_TYPES};
use crate::vocabulary::{
    ARCHIVE_DISPOSITIONS, CLOSE_DISPOSITIONS, FINDING_SEVERITIES, kind_label, status_glyph,
    status_label,
};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};

pub(in crate::tui) fn statuses() -> &'static [&'static str] {
    let field = crate::operations::lookup("task_update")
        .expect("task_update operation")
        .field("status")
        .expect("task status field");
    let crate::operations::Kind::Enum(statuses) = field.kind else {
        unreachable!("task status must be an enum");
    };
    statuses
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum TaskWrite {
    Edit,
    Status,
    Add,
    Move,
    Archive,
    Restore,
    Link,
    Note,
}

impl TaskWrite {
    pub(in crate::tui) fn operation(self) -> &'static str {
        match self {
            Self::Edit | Self::Status => "task_update",
            Self::Add => "task_add",
            Self::Move => "task_move",
            Self::Archive => "task_archive",
            Self::Restore => "task_reopen",
            Self::Link => "task_link",
            Self::Note => "task_note",
        }
    }
}

pub(in crate::tui) struct TaskForm {
    pub write: TaskWrite,
    pub record: Value,
    pub branch: Vec<Value>,
    pub blockers: Vec<String>,
    pub projects: Vec<(String, String)>,
    pub candidates: Vec<Value>,
    pub parent_index: usize,
    pub parent_chosen: bool,
    pub more: bool,
    pub conflict: Option<EditConflict>,
    pub overwrite: bool,
}

pub(in crate::tui) struct EditConflict {
    pub actor: String,
    pub latest: Value,
    pub fields: Vec<(String, String, String)>,
}

pub(in crate::tui) struct MoveResult {
    pub project: String,
    pub source: String,
    pub id: String,
    pub mapping: Vec<(String, String, String)>,
    pub scroll: u16,
}

pub(in crate::tui) fn disposition_label(value: &str) -> String {
    let mut chars = value.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}

pub(in crate::tui) fn status_choice(value: &str) -> String {
    format!("{} {}", status_glyph(value), status_label(value))
}

pub(in crate::tui) fn link_peer<'a>(edge: &'a Value, owner: &Value) -> &'a Value {
    &edge[if edge["target"] == *owner {
        "source"
    } else {
        "target"
    }]
}

pub(in crate::tui) fn link_relation<'a>(edge: &'a Value, owner: &Value) -> &'a str {
    let relation = edge["relation"].as_str().expect("link relation");
    let incoming = edge["target"] == *owner;
    LINK_TYPES
        .iter()
        .find(|(_, kind, reversed)| {
            *kind == relation && (relation == "relate" || *reversed == incoming)
        })
        .map_or(relation, |(label, _, _)| *label)
}

pub(in crate::tui) fn link_text(edge: &Value, owner: &Value) -> String {
    let peer = link_peer(edge, owner).as_str().expect("link peer");
    format!("{} {peer}", link_relation(edge, owner))
}

fn parse_tags(value: &str, enforce_limit: bool) -> Result<Vec<String>> {
    let tags = value
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(|part| part.strip_prefix('#').unwrap_or(part).to_owned())
        .collect::<Vec<_>>();
    crate::ledger::normalize(&tags, enforce_limit)
}

impl Field {
    pub(super) fn changed(&self) -> bool {
        if self.input.value == self.initial {
            return false;
        }
        // Tag initials come from the canonical record. Invalid drafts must survive a reload.
        self.key != "tags"
            || !parse_tags(&self.input.value, false)
                .is_ok_and(|tags| tags.join(", ") == self.initial)
    }
}

fn field_value(record: &Value, key: &str) -> String {
    let value = if matches!(key, "severity" | "evidence" | "blocking") {
        record
            .get(key)
            .filter(|v| !v.is_null())
            .unwrap_or(&record["finding"][key])
    } else {
        &record[key]
    };
    match value {
        Value::Array(tags) if key == "tags" => tags
            .iter()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", "),
        Value::String(text) => text.clone(),
        Value::Bool(value) => value.to_string(),
        _ => String::new(),
    }
}

impl Form {
    fn task_form(
        write: TaskWrite,
        mut base: Map<String, Value>,
        record: Value,
        fields: Vec<Field>,
    ) -> Self {
        base.insert("author".into(), json!({"kind":"owner"}));
        let mut form = Self::local(super::FormKind::Task, base, fields);
        form.keyed = true;
        form.task = Some(TaskForm {
            write,
            record,
            branch: Vec::new(),
            blockers: Vec::new(),
            projects: Vec::new(),
            candidates: Vec::new(),
            parent_index: 0,
            parent_chosen: false,
            more: false,
            conflict: None,
            overwrite: false,
        });
        form
    }

    pub(in crate::tui) fn create(
        project: &str,
        label: &str,
        parent_id: Option<&str>,
        parent: &Value,
    ) -> Self {
        let mut base = Map::from_iter([("project".into(), json!(project))]);
        if let Some(id) = parent_id {
            base.insert("parent".into(), json!(id));
        }
        let kinds = crate::operations::KINDS
            .into_iter()
            .filter(|key| *key != "decision");
        let mut form = Self::task_form(
            TaskWrite::Add,
            base,
            parent.clone(),
            vec![
                Field::text(
                    "type",
                    "Type",
                    if parent_id.is_some() {
                        "sub_task"
                    } else {
                        "task"
                    },
                    true,
                )
                .choice(kinds)
                .with_hint(CHOICE_HINT),
                Field::text("title", "Title", "", true).with_hint("required"),
                Field::text("desc", "Description", "", false)
                    .with_multiline()
                    .with_hint("optional"),
                Field::text("status", "Status", "planned", true)
                    .choice(statuses().iter().copied())
                    .with_hint(CHOICE_HINT),
                Field::text("tags", "Tags", "", false).with_hint("optional, comma-separated"),
            ],
        );
        form.title = format!("New task in {label}");
        if let Some(id) = parent_id {
            form.subtitle = Some(
                format!("Under {id} {}", parent["title"].as_str().unwrap_or(""))
                    .trim_end()
                    .to_owned(),
            );
        } else {
            form.subtitle = Some("Top-level task".into());
            form.enter_newline = true;
        }
        form.submit_label = "create";
        form
    }

    pub(in crate::tui) fn for_task(
        write: TaskWrite,
        mut base: Map<String, Value>,
        record: Value,
    ) -> Result<Self> {
        let id = record["id"].as_str().context("Task has no ID")?;
        let revision = record["revision"]
            .as_u64()
            .context("Task has no revision")?;
        base.insert("if_revision".into(), json!(revision));
        let saved =
            |key, label, required| Field::text(key, label, &field_value(&record, key), required);
        let reason = || Field::text("reason", "Reason", "", false);
        let (title, submit, fields) = match write {
            TaskWrite::Edit => {
                let mut fields = vec![
                    saved("title", "Title", true),
                    saved("next", "Next step", false),
                    saved("desc", "Description", false).with_multiline(),
                    saved("assignee", "Assignee", false),
                    saved("tags", "Tags", false).with_hint("optional, comma-separated"),
                    saved("acceptance", "Acceptance", false).with_multiline(),
                    Field {
                        kind: FieldKind::Disclosure,
                        ..Field::text("more", "More fields", "", false)
                    },
                ];
                let mut extra = Vec::new();
                if matches!(record["type"].as_str(), Some("defect" | "backlog_item"))
                    || !record["finding"].is_null()
                    || record["finding_status"].is_string()
                {
                    extra.extend([
                        saved("severity", "Severity", false)
                            .choice(FINDING_SEVERITIES.iter().copied()),
                        saved("evidence", "Evidence", false).with_multiline(),
                        saved("blocking", "Blocking", false).choice(["true", "false"]),
                    ]);
                }
                extra.extend([
                    saved("pr_url", "PR URL", false),
                    saved("position", "Position", false),
                    saved("working_revision", "Working revision", false),
                ]);
                fields.extend(extra);
                (format!("Edit {id}"), "save", fields)
            }
            TaskWrite::Status => {
                let current = record["status"].as_str().context("Task has no status")?;
                (
                    format!("Change status of {id}"),
                    "change status",
                    vec![
                        Field::text("status", "Status", current, true)
                            .choice(statuses().iter().copied()),
                        Field::text("disposition", "Closed as", "completed", true)
                            .choice(CLOSE_DISPOSITIONS.iter().copied()),
                        reason(),
                    ],
                )
            }
            TaskWrite::Move => (
                format!("Move {id}"),
                "move",
                vec![
                    Field::text("to_project", "Project", "", true).with_hint(CHOICE_HINT),
                    saved("parent", "Parent", false).with_hint("type to filter"),
                ],
            ),
            TaskWrite::Archive => (
                format!("Archive {id}"),
                "archive branch",
                vec![
                    Field::text("archive_disposition", "Archived as", "completed", true)
                        .choice(ARCHIVE_DISPOSITIONS.iter().copied())
                        .with_hint(CHOICE_HINT),
                    reason(),
                ],
            ),
            TaskWrite::Restore => (
                format!("Restore {id}"),
                "restore branch",
                vec![reason().with_hint("optional")],
            ),
            TaskWrite::Link => (
                format!("Link {id} to another task"),
                "link",
                vec![
                    Field::text("relation", "Relation", LINK_TYPES[0].0, true)
                        .choice(LINK_TYPES.iter().map(|(label, _, _)| *label))
                        .with_hint("←→ blocks, duplicates, relates to"),
                    Field::text("targets", "Tasks", "", true).with_hint("IDs, comma-separated"),
                ],
            ),
            TaskWrite::Note => (
                format!("Add note to {id}"),
                "add note",
                vec![
                    Field::text("text", "Note", "", true)
                        .with_hint("required")
                        .with_multiline(),
                ],
            ),
            TaskWrite::Add => unreachable!("creation uses the parent scope"),
        };
        let mut form = Self::task_form(write, base, record, fields);
        form.title = title;
        form.submit_label = submit;
        if write == TaskWrite::Edit {
            form.mapping = ArgumentMapping::Update;
        }
        Ok(form)
    }

    pub(in crate::tui) fn is_write(&self, write: TaskWrite) -> bool {
        self.task.as_ref().is_some_and(|task| task.write == write)
    }

    pub(in crate::tui) fn conflict(&self) -> Option<&EditConflict> {
        self.task.as_ref()?.conflict.as_ref()
    }

    pub(in crate::tui) fn blocked(&self) -> bool {
        self.task
            .as_ref()
            .is_some_and(|task| !task.blockers.is_empty())
    }

    pub(in crate::tui) fn disclosure_focus(&self) -> bool {
        self.focused_field()
            .is_some_and(|field| field.kind == FieldKind::Disclosure)
    }

    pub(in crate::tui) fn toggle_more(&mut self) {
        let task = self.task.as_mut().expect("edit form");
        task.more = !task.more;
    }

    pub(in crate::tui) fn visible_field(&self, index: usize) -> bool {
        let Some(task) = &self.task else { return true };
        match task.write {
            TaskWrite::Edit => {
                task.more
                    || !self.fields[..index]
                        .iter()
                        .any(|field| field.kind == FieldKind::Disclosure)
            }
            TaskWrite::Status => index != 1 || self.fields[0].input.value == "closed",
            _ => true,
        }
    }

    pub(in crate::tui) fn field_display(&self, field: &Field) -> String {
        let value = field.input.value.as_str();
        match field.key.as_str() {
            "type" => kind_label(value).into(),
            "status" if self.is_write(TaskWrite::Status) => status_choice(value),
            "status" => status_label(value).into(),
            "disposition" | "archive_disposition" => disposition_label(value),
            "to_project" => self
                .task
                .as_ref()
                .expect("move form")
                .projects
                .iter()
                .find(|(project, _)| project == value)
                .expect("destination project")
                .1
                .clone(),
            _ => value.into(),
        }
    }

    pub(in crate::tui) fn set_move_projects(&mut self, projects: Vec<(String, String)>) {
        let project = self.base["project"].as_str().expect("move source");
        self.fields[0] = Field::text("to_project", "Project", project, true)
            .choice(projects.iter().map(|(path, _)| path))
            .with_hint(CHOICE_HINT);
        self.task.as_mut().expect("move form").projects = projects;
    }

    pub(in crate::tui) fn parent_matches(&self) -> impl Iterator<Item = &Value> {
        let task = self.task.as_ref().expect("move form");
        let project = &self.fields[0].input.value;
        let query = self.fields[1].input.value.trim().to_lowercase();
        task.candidates.iter().filter(move |row| {
            row["project"] == *project
                && row["type"] != "decision"
                && !task.branch.iter().any(|member| {
                    member["id"] == row["id"] && row["project"] == self.base["project"]
                })
                && ["id", "title"].iter().any(|key| {
                    row[key]
                        .as_str()
                        .is_some_and(|text| text.to_lowercase().contains(&query))
                })
        })
    }

    pub(in crate::tui) fn reset_parent_selection(&mut self) {
        if let Some(task) = &mut self.task
            && task.write == TaskWrite::Move
        {
            task.parent_index = 0;
            task.parent_chosen = false;
        }
    }
    pub(in crate::tui) fn choosing_parent(&self) -> bool {
        self.is_write(TaskWrite::Move)
            && self.focus == Focus::Field(1)
            && !self.task.as_ref().unwrap().parent_chosen
            && !self.fields[1].input.value.trim().is_empty()
            && self.fields[1].input.value != self.fields[1].initial
            && self.parent_matches().next().is_some()
    }
    pub(in crate::tui) fn move_parent(&mut self, delta: isize) {
        let count = self.parent_matches().count();
        let task = self.task.as_mut().expect("move form");
        task.parent_index = task
            .parent_index
            .saturating_add_signed(delta)
            .min(count.saturating_sub(1));
    }
    pub(in crate::tui) fn choose_parent(&mut self) {
        let index = self.task.as_ref().expect("move form").parent_index;
        let id = self.parent_matches().nth(index).expect("selected parent")["id"]
            .as_str()
            .unwrap()
            .to_owned();
        self.select_parent(&id);
    }
    pub(in crate::tui) fn select_parent(&mut self, parent: &str) {
        let task = self.task.as_mut().unwrap();
        task.parent_index = 0;
        task.parent_chosen = true;
        self.fields[1].input = Editor::from(parent);
        self.focus = Focus::Field(1);
    }

    pub(in crate::tui) fn link_targets(&self) -> impl Iterator<Item = &str> {
        self.fields[1]
            .input
            .value
            .split(',')
            .map(str::trim)
            .filter(|id| !id.is_empty())
    }

    pub(super) fn task_choice_changed(&mut self, index: usize) {
        let field = &self.fields[index];
        if field.key == "to_project" && self.is_write(TaskWrite::Move) {
            let returning = field.input.value == field.initial;
            self.reset_parent_selection();
            let parent = &mut self.fields[1];
            parent.input = if returning {
                Editor::from(&parent.initial)
            } else {
                Editor::default()
            };
        }
    }

    pub(super) fn has_refusal_focus_stop(&self) -> bool {
        !self.is_write(TaskWrite::Status)
    }

    pub(super) fn include_task_field(&self, index: usize) -> bool {
        !self.is_write(TaskWrite::Status) || self.visible_field(index)
    }

    pub(super) fn edit_field_argument(field: &Field) -> Result<Value> {
        Ok(match (field.key.as_str(), field.input.value.as_str()) {
            ("tags", value) => json!(value),
            ("next" | "assignee" | "position" | "pr_url", "") => Value::Null,
            ("desc" | "acceptance" | "working_revision", "") => json!(""),
            (_, "") => anyhow::bail!("{} cannot be empty", field.label),
            ("blocking", value) => json!(value.parse::<bool>()?),
            (_, value) => json!(value),
        })
    }

    pub(in crate::tui) fn open_conflict(
        &mut self,
        latest: Value,
        actor: String,
        changed: &[Value],
    ) -> bool {
        let fields = self
            .fields
            .iter()
            .filter(|field| field.changed())
            .filter_map(|field| {
                let mine = if field.key == "tags" {
                    parse_tags(&field.input.value, true)
                        .map(|tags| tags.join(", "))
                        .unwrap_or_else(|_| field.input.value.clone())
                } else {
                    field.input.value.clone()
                };
                let saved = field_value(&latest, &field.key);
                (saved != field.initial || changed.iter().any(|key| *key == field.key))
                    .then(|| (field.label.clone(), mine, saved))
            })
            .collect::<Vec<_>>();
        if fields.is_empty() {
            self.keep_guard(&latest);
            false
        } else {
            self.task.as_mut().expect("edit form").conflict = Some(EditConflict {
                actor,
                latest,
                fields,
            });
            true
        }
    }

    pub(super) fn map_task_arguments(&self, args: &mut Map<String, Value>) -> Result<()> {
        if let Some(Value::String(raw)) = args.get("tags") {
            let tags = parse_tags(raw, self.kind != super::FormKind::TaskFilters)?;
            if tags.is_empty() && !self.is_write(TaskWrite::Edit) {
                args.remove("tags");
            } else {
                args.insert("tags".into(), json!(tags));
            }
        }
        let Some(task) = &self.task else {
            return Ok(());
        };
        match task.write {
            TaskWrite::Status => {
                ensure!(
                    args["status"] != task.record["status"],
                    "Choose a different status"
                );
            }
            TaskWrite::Link => {
                let (_, relation, incoming) = LINK_TYPES
                    .iter()
                    .find(|(label, _, _)| args["relation"] == *label)
                    .expect("selected relation");
                let targets = self.link_targets().collect::<Vec<_>>();
                ensure!(!targets.is_empty(), "Enter at least one task ID");
                if *incoming {
                    ensure!(
                        targets.len() == 1,
                        "Enter one source task ID for this relation"
                    );
                    let owner = args
                        .insert("task".into(), json!(targets[0]))
                        .expect("link owner");
                    args.insert("targets".into(), json!([owner]));
                    args.remove("if_revision");
                } else {
                    args.insert("targets".into(), json!(targets));
                }
                args.insert("relation".into(), json!(relation));
            }
            TaskWrite::Move => {
                let query = self.fields[1].input.value.trim();
                if query.is_empty() {
                    args.insert("root".into(), json!(true));
                } else {
                    let mut matches = self.parent_matches();
                    let candidate = matches.next().context("Choose a parent task")?;
                    let row = if candidate["id"] == query {
                        candidate
                    } else if let Some(exact) = matches.find(|row| row["id"] == query) {
                        exact
                    } else {
                        ensure!(self.parent_matches().count() == 1, "Choose one parent task");
                        candidate
                    };
                    args.insert("parent".into(), row["id"].clone());
                }
                if args["to_project"] == args["project"] {
                    args.remove("to_project");
                }
            }
            TaskWrite::Restore => {
                args.remove("if_revision");
            }
            _ => {}
        }
        Ok(())
    }
}
