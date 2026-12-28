use super::{ArgumentMapping, Editor, Field, FieldKind, Focus, Form, LINK_TYPES, choice_hint};
use crate::presentation::{kind_label, status_glyph, status_label};
use crate::tui::model::TaskWrite;
use crate::vocabulary::{ARCHIVE_DISPOSITIONS, CLOSE_DISPOSITIONS, FINDING_SEVERITIES};
use anyhow::{Context, Result, ensure};
use serde_json::{Map, Value, json};
use std::collections::HashSet;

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

pub(in crate::tui) struct TaskForm {
    pub write: TaskWrite,
    pub record: Value,
    pub branch: Vec<Value>,
    pub blockers: Vec<String>,
    pub projects: Vec<(String, String)>,
    pub candidates: Vec<Value>,
    pub link_target: Option<String>,
    pub attempted_links: HashSet<String>,
    pub parent_index: usize,
    pub picker: crate::tui::picker::Picker,
    pub parent_chosen: bool,
    pub more: bool,
    pub conflict: Option<EditConflict>,
    pub overwrite: bool,
}

impl TaskForm {
    pub(in crate::tui) fn branch_tasks(&self) -> u64 {
        self.record["branch_counts"]["tasks"]
            .as_u64()
            .expect("branch task count")
    }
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

fn parse_tags(value: &str, enforce_limit: bool) -> Result<Vec<String>> {
    let tags = value
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .map(|part| part.strip_prefix('#').unwrap_or(part).to_owned())
        .collect::<Vec<_>>();
    crate::vocabulary::normalize(&tags, enforce_limit)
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
            link_target: None,
            attempted_links: HashSet::new(),
            parent_index: 0,
            picker: Default::default(),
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
        let kinds = crate::vocabulary::KINDS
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
                .with_hint(choice_hint()),
                Field::text("title", "Title", "", true).with_hint("required"),
                Field::text("desc", "Description", "", false)
                    .with_multiline()
                    .with_hint("optional"),
                Field::text("status", "Status", "planned", true)
                    .choice(statuses().iter().copied())
                    .with_hint(choice_hint()),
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
                    Field::text("to_project", "Project", "", true).with_hint(choice_hint()),
                    saved("parent", "Parent", false).with_hint("type to filter"),
                ],
            ),
            TaskWrite::Archive => (
                format!("Archive {id}"),
                "archive branch",
                vec![
                    Field::text("archive_disposition", "Archived as", "completed", true)
                        .choice(ARCHIVE_DISPOSITIONS.iter().copied())
                        .with_hint(choice_hint()),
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
                        .with_hint(format!(
                            "{} blocks, duplicates, relates to",
                            crate::tui::command::hints::HintId::Change.chord()
                        )),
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
        if let Focus::Field(index) = self.focus
            && !self.visible_field(index)
        {
            self.focus = Focus::Field(
                self.fields
                    .iter()
                    .position(|field| field.kind == FieldKind::Disclosure)
                    .expect("edit disclosure"),
            );
        }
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
            "severity" => crate::tui::model::severity_label(value),
            "status" if self.is_write(TaskWrite::Status) => status_choice(value),
            "status" => status_label(value).into(),
            "disposition" | "archive_disposition" => disposition_label(value),
            "project" if self.kind == super::FormKind::TimelineFilter => {
                let ArgumentMapping::Timeline(projects) = &self.mapping else {
                    unreachable!("timeline project")
                };
                if value.is_empty() {
                    "All Projects".into()
                } else {
                    projects
                        .iter()
                        .find(|(path, _)| path == value)
                        .expect("timeline project")
                        .1
                        .clone()
                }
            }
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
            .with_hint(choice_hint());
        self.task.as_mut().expect("move form").projects = projects;
    }

    pub(in crate::tui) fn parent_matches(&self) -> impl Iterator<Item = &Value> {
        self.task
            .as_ref()
            .expect("move form")
            .candidates
            .iter()
            .filter(|row| self.matches_parent(row))
    }

    pub(in crate::tui) fn matches_parent(&self, row: &Value) -> bool {
        let task = self.task.as_ref().expect("move form");
        row["project"] == self.fields[0].input.value
            && row["type"] != "decision"
            && !task
                .branch
                .iter()
                .any(|member| member["id"] == row["id"] && row["project"] == self.base["project"])
    }

    pub(in crate::tui) fn text_changed(&mut self) {
        if self.is_write(TaskWrite::Link) {
            let task = self.task.as_mut().unwrap();
            task.attempted_links.clear();
            task.picker.edit();
            self.advance_link_target();
        } else {
            self.reset_parent_selection();
        }
    }

    fn reset_parent_selection(&mut self) {
        if let Some(task) = &mut self.task
            && task.write == TaskWrite::Move
        {
            task.parent_index = 0;
            task.parent_chosen = false;
            task.candidates.clear();
            task.picker.edit();
        }
    }
    pub(in crate::tui) fn choosing_parent(&self) -> bool {
        self.is_write(TaskWrite::Move)
            && self.focus == Focus::Field(1)
            && !self.task.as_ref().unwrap().parent_chosen
            && !self.fields[1].input.value.trim().is_empty()
            && self.fields[1].input.value != self.fields[1].initial
            && (self.parent_matches().next().is_some() || {
                let picker = &self.task.as_ref().unwrap().picker;
                picker.more() || picker.first_page_pending()
            })
    }
    pub(in crate::tui) fn move_parent(&mut self, delta: isize) {
        let count = self.parent_matches().count();
        let task = self.task.as_mut().expect("move form");
        task.picker.step(&mut task.parent_index, count, delta);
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
        task.picker.select(&mut task.parent_index, 0);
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

    fn selected_relation(&self) -> (&'static str, bool) {
        let (_, relation, incoming) = LINK_TYPES
            .iter()
            .find(|(label, _, _)| self.fields[0].input.value == *label)
            .expect("selected relation");
        (relation, *incoming)
    }

    pub(super) fn incoming_link(&self) -> bool {
        self.is_write(TaskWrite::Link) && self.selected_relation().1
    }

    pub(super) fn link_source(&self) -> Option<&Value> {
        let mut targets = self.link_targets();
        let id = targets.next()?;
        if targets.next().is_some() {
            return None;
        }
        self.task
            .as_ref()?
            .candidates
            .iter()
            .find(|row| row["id"] == id)
    }

    pub(in crate::tui) fn advance_link_target(&mut self) -> bool {
        let task = self.task.as_ref().expect("link form");
        let next = self
            .link_targets()
            .find(|id| {
                !task.attempted_links.contains(*id)
                    && !task.candidates.iter().any(|row| row["id"] == *id)
            })
            .map(str::to_owned);
        let task = self.task.as_mut().unwrap();
        task.link_target = next;
        if task.link_target.is_none() {
            task.picker.due = None;
        }
        task.link_target.is_some()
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
                let (relation, incoming) = self.selected_relation();
                let targets = self.link_targets().collect::<Vec<_>>();
                ensure!(!targets.is_empty(), "Enter at least one task ID");
                if incoming {
                    ensure!(
                        targets.len() == 1,
                        "Enter one source task ID for this relation"
                    );
                    let owner = args
                        .insert("task".into(), json!(targets[0]))
                        .expect("link owner");
                    args.insert("targets".into(), json!([owner]));
                    let revision = self
                        .link_source()
                        .and_then(|row| row["revision"].as_u64())
                        .context("Read the source task before adding this link")?;
                    args.insert("if_revision".into(), revision.into());
                } else {
                    args.insert("targets".into(), json!(targets));
                }
                args.insert("relation".into(), json!(relation));
            }
            TaskWrite::Move => {
                let query = self.fields[1].input.value.trim();
                if query.is_empty() {
                    args.remove("parent");
                    args.insert("root".into(), json!(true));
                } else {
                    let mut matches = self.parent_matches();
                    let candidate = matches.next().context("Choose a parent task")?;
                    let row = if candidate["id"] == query {
                        candidate
                    } else if let Some(exact) = matches.find(|row| row["id"] == query) {
                        exact
                    } else {
                        ensure!(
                            !task.picker.more()
                                && !task.picker.first_page_pending()
                                && self.parent_matches().count() == 1,
                            "Choose one parent task"
                        );
                        candidate
                    };
                    args.insert("parent".into(), row["id"].clone());
                }
                if args["to_project"] == args["project"] {
                    args.remove("to_project");
                }
            }
            _ => {}
        }
        Ok(())
    }
}
