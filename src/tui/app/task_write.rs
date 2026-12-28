use super::{
    App, CHOOSE_PROJECT_FIRST, Form, Layer, Mode, Pending, Query, TaskWrite, author_label,
    owner_id, task_label,
};
use crate::error::ErrorCode;
use crate::operations::into_arguments;
use crate::presentation::status_label;
use crate::tui::form::{
    MoveResult, Refusal, RequestKey, choice_hint, disposition_label, link_relation,
};
use crate::tui::service::{EditLatest, ServiceError, TaskWriteDetails, TaskWriteRequest};
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};
use std::collections::HashSet;

#[derive(Clone)]
pub(in crate::tui) struct TaskTarget {
    pub project: String,
    pub record: Value,
}

pub(super) fn is_archived(record: &Value) -> bool {
    record["archived"] == true
        || (record["type"] == "decision" || record["resolution"].is_string())
            && (record["historical"] == true || record["ancestor_historical"] == true)
}

impl TaskTarget {
    pub fn archived(&self) -> bool {
        is_archived(&self.record)
    }
    pub fn root(&self) -> bool {
        self.record["parent"].is_null()
            && self.record["ancestors"][0].is_null()
            && self.record["root"]["id"]
                .as_str()
                .is_none_or(|root| owner_id(&self.record) == root)
    }
    pub fn decision(&self) -> bool {
        self.record["type"] == "decision"
    }
}

pub(in crate::tui) struct LinkChoices {
    pub(super) project: String,
    pub owner: Value,
    pub links: Vec<Value>,
    pub picker: super::Picker,
    pub selected: usize,
}

pub(in crate::tui) struct LinkConfirmation {
    pub link: Value,
    project: String,
    pub owner: Value,
    revision: Option<u64>,
    request_key: RequestKey,
    pub refusal: Option<Refusal>,
    pub show_code: bool,
}

impl App {
    pub(in crate::tui) fn target(&self) -> Option<TaskTarget> {
        if let Some(target) = &self.action_target {
            return Some(target.clone());
        }
        if let Some(task) = &self.inspector {
            return Some(TaskTarget {
                project: task.project.clone(),
                record: task.record.clone(),
            });
        }
        if self.loc.view == super::View::Decision {
            return Some(TaskTarget {
                project: self.loc.project.clone()?,
                record: self.loc.owner.clone(),
            });
        }
        if !matches!(
            self.loc.view,
            super::View::Workspace
                | super::View::Tree(_)
                | super::View::AllTasks(_)
                | super::View::AllFlows(_)
                | super::View::Inbox(_)
        ) {
            return None;
        }
        let record = self.selected_record()?;
        let project = self.item_project(record)?;
        if self.project_error(&project).is_some() {
            return None;
        }
        Some(TaskTarget {
            project,
            record: record.clone(),
        })
    }

    fn take_target(&mut self) -> Result<TaskTarget> {
        let target = self.target().context("Select a task first")?;
        self.set_actions(None);
        Ok(target)
    }

    pub(in crate::tui) fn append_log(&mut self) -> Result<()> {
        let target = self.take_target()?;
        ensure!(
            target.root() && !target.archived() && !target.decision(),
            "Select an active top-level task"
        );
        if target.record["revision"].is_u64()
            && (self.inspector.is_some()
                || !matches!(self.loc.view, super::View::AllFlows(_))
                    && target.record["queue"] != "waiting")
        {
            let scope = json!({"project":target.project,"task":owner_id(&target.record)});
            self.open_log(scope, &target.record)
        } else {
            self.request_task_write(TaskWriteRequest::AppendLog, target.project, &target.record)
        }
    }

    fn open_log(&mut self, mut scope: Value, record: &Value) -> Result<()> {
        ensure!(
            record["parent"].is_null(),
            "Select an active top-level task"
        );
        scope["if_revision"] = record["revision"]
            .as_u64()
            .context("Task has no revision")?
            .into();
        self.set_mode(Mode::form(Form::append_log(into_arguments(scope))));
        Ok(())
    }

    pub(in crate::tui) fn write_on_task(&mut self, write: TaskWrite) -> Result<()> {
        let target = self.take_target()?;
        let record = target.record;
        if write == TaskWrite::Add {
            self.create_task(Some(target.project), record)
        } else {
            self.request_task_write(TaskWriteRequest::Form(write), target.project, &record)
        }
    }

    fn task_projects(&self) -> impl Iterator<Item = &str> {
        let failed: HashSet<_> = self.failed_projects().collect();
        self.projects
            .iter()
            .map(String::as_str)
            .filter(move |path| !failed.contains(path))
    }

    pub(super) fn create_task(&mut self, project: Option<String>, parent: Value) -> Result<()> {
        let options = project
            .is_none()
            .then(|| self.task_projects().collect::<Vec<_>>());
        let project = project
            .as_deref()
            .or_else(|| options.as_ref()?.first().copied())
            .context(CHOOSE_PROJECT_FIRST)?;
        let mut form = Form::create(
            project,
            self.label(project),
            owner_id(&parent).as_str(),
            &parent,
        );
        if let Some(options) = options {
            form.title = "New task".into();
            form.fields.insert(
                0,
                crate::tui::form::Field::text("project", "Project", project, true)
                    .choice(options)
                    .with_hint(choice_hint()),
            );
        }
        self.set_mode(Mode::form(form));
        Ok(())
    }

    pub(in crate::tui) fn open_link_choices(&mut self) -> Result<()> {
        let target = self.take_target()?;
        self.request_task_write(TaskWriteRequest::Unlink, target.project, &target.record)
    }

    pub(super) fn request_task_write(
        &mut self,
        write: TaskWriteRequest,
        project: String,
        record: &Value,
    ) -> Result<()> {
        let task = owner_id(record).as_str().context("Select a task first")?;
        let scope = json!({"project":project,"task":task});
        let pending = Pending::Prepare {
            write,
            scope: scope.clone(),
        };
        self.request(
            pending,
            Query::TaskWriteDetails {
                write,
                scope: into_arguments(scope),
            },
        );
        Ok(())
    }

    pub(super) fn prepare_task_form(
        &mut self,
        write: TaskWriteRequest,
        scope: &Value,
        details: TaskWriteDetails,
    ) -> Result<()> {
        let TaskWriteDetails {
            record,
            branch,
            passes,
            unlisted_passes,
            links,
            next_cursor,
        } = details;
        ensure!(
            scope["task"] == record["id"],
            "Daemon returned a different owner"
        );
        ensure!(
            record["project"].is_null() || scope["project"] == record["project"],
            "Daemon returned a different project"
        );
        let project = scope["project"].as_str().expect("task project");
        let archived = is_archived(&record);
        ensure!(
            matches!(write, TaskWriteRequest::Form(TaskWrite::Restore)) || !archived,
            "Archived tasks are read-only"
        );
        let write = match write {
            TaskWriteRequest::Form(write) => write,
            TaskWriteRequest::AppendLog => return self.open_log(scope.clone(), &record),
            TaskWriteRequest::Unlink => {
                ensure!(!links.is_empty(), "This task has no links.");
                self.set_actions(Some(0));
                self.link_choices = Some(LinkChoices {
                    project: project.into(),
                    owner: record,
                    links,
                    picker: super::Picker::first(next_cursor),
                    selected: 0,
                });
                return Ok(());
            }
        };
        if write == TaskWrite::Archive {
            ensure!(
                record["parent"].is_null(),
                "Only top-level tasks can be archived"
            );
        }
        if write == TaskWrite::Restore {
            ensure!(
                record["parent"].is_null(),
                "Open the root task to restore this branch."
            );
            ensure!(record["archived"] == true, "This task is not archived.");
        }
        let mut form = Form::for_task(write, into_arguments(scope.clone()), record)?;
        let task = form.task.as_mut().expect("task form");
        if matches!(
            write,
            TaskWrite::Move | TaskWrite::Archive | TaskWrite::Restore
        ) {
            let descendants = task
                .branch_tasks()
                .checked_sub(1)
                .context("Invalid branch task count")?;
            if descendants > 0 {
                form.title.push_str(&format!(
                    " and its {}",
                    crate::presentation::counted(descendants, "descendant")
                ));
            }
        }
        task.branch = branch;
        match write {
            TaskWrite::Move => {
                let mut projects: Vec<_> = self
                    .task_projects()
                    .map(|path| (path.to_owned(), self.label(path).to_owned()))
                    .collect();
                if !projects.iter().any(|(path, _)| path == project) {
                    projects.push((project.into(), self.label(project).into()));
                }
                form.set_move_projects(projects);
            }
            TaskWrite::Archive => {
                for pass in &passes {
                    let key = pass["key"].as_str().context("Missing pass key")?;
                    let owner = pass["task_id"].as_str().context("Missing pass task ID")?;
                    task.blockers.push(format!(
                        "A pass is still in progress. Finish {key} on {owner} first."
                    ));
                }
                if unlisted_passes > 0 {
                    task.blockers.push(format!("and {unlisted_passes} more"));
                }
                let flows = task
                    .branch
                    .iter()
                    .filter(|row| {
                        row["flow_state"]
                            .as_str()
                            .is_some_and(|state| state != "closed")
                    })
                    .map(|row| row["id"].as_str().expect("branch task ID"))
                    .collect::<Vec<_>>();
                if !flows.is_empty() {
                    task.blockers
                        .push(format!("Open flows in this branch: {}.", flows.join(", ")));
                    task.blockers
                        .push("Agents close flows over MCP or the CLI.".into());
                }
            }
            TaskWrite::Restore => {
                let event = &task.record["archive"];
                let disposition = disposition_label(
                    event["disposition"]
                        .as_str()
                        .context("Missing archive disposition")?,
                );
                let prior = status_label(
                    event["previous_status"]
                        .as_str()
                        .context("Missing prior status")?,
                );
                let actor = event
                    .get("author")
                    .filter(|a| !a.is_null())
                    .map_or_else(String::new, |a| format!(" by {}", author_label(a)));
                let age = event["recorded_at"]
                    .as_str()
                    .and_then(|time| time.parse().ok())
                    .map_or_else(String::new, |time| {
                        format!(" {}", crate::tui::time::age(time, jiff::Timestamp::now()))
                    });
                form.subtitle = Some(format!(
                    "Archived as {disposition}{actor}{age}. It returns as {prior}."
                ));
            }
            _ => {}
        }
        if write == TaskWrite::Status
            && let Some(inspector) = &mut self.inspector
            && inspector.tab != super::TaskTab::Work
        {
            inspector.change_tab(super::TaskTab::Work);
            inspector.index = 0;
            self.reload_inspector();
        }
        if let Mode::Form(previous) = &self.mode {
            form.keep_edits(previous);
            if write == TaskWrite::Move && !form.fields[1].input.value.is_empty() {
                form.text_changed();
            }
            self.deferred = None;
            self.refresh.draft_request = None;
        }
        self.set_mode(Mode::form(form));
        Ok(())
    }

    pub(in crate::tui) fn link_choices(&self) -> Option<&LinkChoices> {
        self.link_choices.as_ref()
    }

    pub(in crate::tui) fn link_choices_mut(&mut self) -> Option<&mut LinkChoices> {
        self.link_choices.as_mut()
    }

    pub(in crate::tui) fn select_link_choice(&mut self, index: usize) {
        let choices = self.link_choices_mut().expect("link choices");
        choices.picker.select(&mut choices.selected, index);
    }

    pub(in crate::tui) fn choose_link(&mut self) {
        let choices = self.link_choices.as_ref().expect("link choices");
        if choices.selected == choices.links.len() {
            self.more_choices();
        } else {
            self.confirm_remove_link(choices.links[choices.selected].clone());
        }
    }

    pub(in crate::tui) fn link_confirmation(&self) -> &LinkConfirmation {
        self.link_confirmation
            .as_ref()
            .expect("remove-link confirmation")
    }

    fn link_confirmation_mut(&mut self) -> &mut LinkConfirmation {
        self.link_confirmation
            .as_mut()
            .expect("remove-link confirmation")
    }

    pub(in crate::tui) fn confirm_remove_link(&mut self, link: Value) {
        let (project, owner) = match (&self.link_choices, &self.inspector) {
            (Some(choices), _) => (&choices.project, &choices.owner),
            (None, Some(task)) => (&task.project, &task.record),
            (None, None) => unreachable!("link removal requires a picker or a selected link"),
        };
        let revision = if link["edge"]["source"] == owner["id"] {
            owner["revision"].as_u64()
        } else {
            None
        };
        self.link_confirmation = Some(LinkConfirmation {
            link,
            project: project.clone(),
            owner: owner["id"].clone(),
            revision,
            request_key: RequestKey::default(),
            refusal: None,
            show_code: false,
        });
        self.set_layer(Layer::RemoveLink, true);
    }

    pub(in crate::tui) fn close_remove_link(&mut self) {
        self.set_layer(Layer::RemoveLink, false);
        self.link_confirmation = None;
    }

    pub(super) fn close_missing_link_confirmation(&mut self) {
        let Some(confirmation) = &self.link_confirmation else {
            return;
        };
        let Some(task) = &self.inspector else {
            return;
        };
        let links = &task.work["links"];
        if confirmation.project == task.project
            && confirmation.owner == task.record["id"]
            && let Some(rows) = links["items"].as_array()
            && (self.link_choices.is_none() || links["next_cursor"].is_null())
            && !rows
                .iter()
                .any(|row| row["edge"] == confirmation.link["edge"])
        {
            self.close_remove_link();
            if self.link_choices.is_some() {
                self.set_actions(None);
            }
        }
    }

    pub(in crate::tui) fn toggle_unlink_code(&mut self) {
        let confirmation = self.link_confirmation_mut();
        confirmation.show_code = !confirmation.show_code;
    }

    pub(in crate::tui) fn submit_unlink(&mut self) -> Result<()> {
        if self.refuse_offline_write() {
            return Ok(());
        }
        let confirmation = self.link_confirmation_mut();
        confirmation.refusal = None;
        confirmation.show_code = false;
        if let Some(revision) = confirmation.revision {
            let mut args = into_arguments(json!({
                "project":confirmation.project, "task":confirmation.link["edge"]["source"],
                "targets":[confirmation.link["edge"]["target"]], "relation":confirmation.link["edge"]["relation"],
                "author":{"kind":"owner"}, "if_revision":revision
            }));
            confirmation.request_key.apply(&mut args)?;
            self.request(
                Pending::Unlink,
                Query::Operation {
                    name: "task_unlink".into(),
                    args,
                    edit_fields: None,
                },
            );
        } else {
            let scope =
                json!({"project":confirmation.project,"task":confirmation.link["edge"]["source"]});
            self.call(Pending::UnlinkSource, "task_show", scope);
        }
        Ok(())
    }

    pub(super) fn unlink_source_read(&mut self, source: &Value) -> Result<()> {
        let confirmation = self.link_confirmation_mut();
        ensure!(
            source["id"] == confirmation.link["edge"]["source"]
                && (source["project"].is_null() || source["project"] == confirmation.project),
            "Daemon returned a different link source."
        );
        confirmation.revision = Some(
            source["revision"]
                .as_u64()
                .context("Link source has no revision")?,
        );
        self.submit_unlink()
    }

    pub(super) fn refuse_unlink(&mut self, error: &anyhow::Error) {
        let confirmation = self.link_confirmation_mut();
        confirmation.refusal = Some(Refusal::from_error(error));
        confirmation.show_code = false;
    }

    pub(super) fn link_removed(&mut self) {
        let confirmation = self
            .link_confirmation
            .take()
            .expect("remove-link confirmation");
        let peer = confirmation.link["peer"]["id"].as_str().expect("link peer");
        let relation =
            link_relation(&confirmation.link["edge"], &confirmation.owner).to_lowercase();
        let owner = confirmation.owner.as_str().expect("link owner");
        self.close_remove_link();
        self.set_actions(None);
        self.toast(format!("Removed the link {relation} {peer} from {owner}."));
        self.inspector_written(Value::Null);
    }

    pub(super) fn read_edit_conflict(&mut self, error: &ServiceError) -> bool {
        let Mode::Form(form) = &self.mode else {
            return false;
        };
        if !form.is_write(TaskWrite::Edit)
            || error.code != Some(ErrorCode::Conflict)
            || !error.detail["current_revision"].is_u64()
        {
            return false;
        }
        let scope = form.reload_scope();
        let args = into_arguments(json!({"project":scope["project"],"task":scope["task"]}));
        let changed = error.detail["changed_fields"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        self.request(Pending::EditLatest(changed), Query::EditLatest(args));
        true
    }

    pub(super) fn resolve_edit_conflict(&mut self, changed: &[Value], data: EditLatest) {
        let Mode::Form(form) = &mut self.mode else {
            return;
        };
        let EditLatest {
            record: latest,
            author,
        } = data;
        let scope = form.reload_scope();
        if latest["id"] != scope["task"]
            || latest["revision"].as_u64() <= scope["if_revision"].as_u64()
        {
            form.refuse(&anyhow::anyhow!(
                "The latest task revision could not be read."
            ));
            return;
        }
        let actor = author_label(&author);
        if !form.open_conflict(latest, actor, changed)
            && let Err(error) = self.submit()
        {
            self.error(format!("{error:#}"));
        }
    }

    pub(in crate::tui) fn finish_edit_conflict(&mut self, overwrite: bool) -> Result<()> {
        let Mode::Form(form) = &mut self.mode else {
            unreachable!("edit form")
        };
        let task = form.task.as_mut().expect("edit form");
        let conflict = task.conflict.take().expect("edit conflict");
        if overwrite {
            task.overwrite = true;
            form.keep_guard(&conflict.latest);
            self.submit()
        } else {
            let scope = into_arguments(form.reload_scope());
            let mut saved = Form::for_task(TaskWrite::Edit, scope, conflict.latest)?;
            saved.task.as_mut().expect("edit form").more = task_more(form);
            self.set_mode(Mode::form(saved));
            self.deferred = None;
            self.refresh.draft_request = None;
            self.toast("Loaded the saved version. Your draft was discarded.");
            Ok(())
        }
    }

    pub(super) fn reload_task_form(&mut self, latest: Value) {
        let Mode::Form(form) = &mut self.mode else {
            return;
        };
        let scope = form.reload_scope();
        if latest["id"] != scope["task"] || !latest["revision"].is_u64() {
            form.refuse(&anyhow::anyhow!(
                "Daemon returned a different task or no revision."
            ));
            return;
        }
        let dirty = form.dirty();
        if let Some(write @ (TaskWrite::Edit | TaskWrite::Status)) =
            form.task.as_ref().map(|task| task.write)
        {
            match Form::for_task(write, into_arguments(scope), latest.clone()) {
                Ok(mut next) => {
                    next.task.as_mut().expect("task form").more = task_more(form);
                    next.keep_edits(form);
                    self.set_mode(Mode::form(next));
                }
                Err(error) => {
                    form.refuse(&error);
                    return;
                }
            }
        } else {
            form.keep_guard(&latest);
        }
        self.deferred = None;
        self.refresh.draft_request = None;
        if !dirty {
            return;
        }
        self.toast(format!(
            "Reloaded {}. Your draft was kept.",
            task_label(&latest)
        ));
    }

    pub(super) fn task_written(&mut self, form: Form, data: Value) -> Result<()> {
        let scope = form.reload_scope();
        let task = form.task.expect("task form");
        let owner = scope["task"].as_str().unwrap_or("");
        let message = match task.write {
            TaskWrite::Edit if task.overwrite => {
                "Saved over the newer version. Both versions are in history.".into()
            }
            TaskWrite::Edit => "Changes saved.".into(),
            TaskWrite::Status => {
                let status = data["status"].as_str().context("Missing saved status")?;
                format!("{owner} is now {}.", status_label(status))
            }
            TaskWrite::Add => {
                let id = data["id"].as_str().context("Missing new task ID")?;
                self.mark_trees_dirty();
                self.start_inspector(data.clone())?;
                self.toast(format!("Created {id}."));
                return Ok(());
            }
            TaskWrite::Move if data["mapping"].is_array() => {
                let project = data["project"]
                    .as_str()
                    .context("Missing move destination")?
                    .to_owned();
                let id = data["id"]
                    .as_str()
                    .context("Missing moved task ID")?
                    .to_owned();
                let mapping = data["mapping"]
                    .as_array()
                    .expect("move mapping")
                    .iter()
                    .map(|entry| {
                        let from = entry["source_id"].as_str().context("Missing source ID")?;
                        let to = entry["destination_id"]
                            .as_str()
                            .context("Missing destination ID")?;
                        let title = task
                            .branch
                            .iter()
                            .find(|row| row["id"] == from)
                            .and_then(|row| row["title"].as_str())
                            .unwrap_or("");
                        Ok((from.into(), to.into(), title.into()))
                    })
                    .collect::<Result<Vec<_>>>()?;
                self.close_inspector();
                self.mark_trees_dirty();
                self.move_result = Some(MoveResult {
                    project,
                    source: scope["project"].as_str().expect("move source").into(),
                    id,
                    mapping,
                    scroll: 0,
                });
                self.set_layer(Layer::MoveResult, true);
                return Ok(());
            }
            TaskWrite::Move => format!("{owner} moved."),
            TaskWrite::Archive => format!("{owner} archived as {}.", form.fields[0].input.value),
            TaskWrite::Restore => format!("{owner} restored."),
            TaskWrite::Link => "Link added.".into(),
            TaskWrite::Note => "Note added.".into(),
        };
        self.toast(message);
        if self.inspector.is_some() {
            self.inspector_written(data);
        } else {
            self.mark_trees_dirty();
            self.load(false);
        }
        Ok(())
    }

    pub(in crate::tui) fn close_move_result(&mut self, open: bool) -> Result<()> {
        self.set_layer(Layer::MoveResult, false);
        let result = self.move_result.take().expect("move result");
        if open {
            self.start_inspector(json!({"project":result.project,"id":result.id}))?;
        }
        Ok(())
    }
}

fn task_more(form: &Form) -> bool {
    form.task.as_ref().expect("task form").more
}
