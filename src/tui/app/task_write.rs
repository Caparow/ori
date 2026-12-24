use super::{
    App, Form, Layer, Mode, Pending, Query, TaskWrite, author_label, owner_id, task_label,
};
use crate::error::ErrorCode;
use crate::operations::into_arguments;
use crate::tui::form::{
    MoveResult, Refusal, RequestKey, disposition_label, link_peer, link_relation,
};
use crate::tui::service::{EditLatest, ServiceError, TaskWriteDetails, TaskWriteRequest};
use crate::vocabulary::status_label;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

#[derive(Clone)]
pub(in crate::tui) struct TaskTarget {
    pub project: String,
    pub record: Value,
}

impl TaskTarget {
    pub fn archived(&self) -> bool {
        ["archived", "historical", "ancestor_historical"]
            .iter()
            .any(|&key| self.record[key] == true)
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
    project: String,
    pub owner: Value,
    pub links: Vec<Value>,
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
        let record = self.rows.get(self.loc.index)?;
        owner_id(record).as_str()?;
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
        let scope = json!({"project":target.project,"task":owner_id(&target.record)});
        self.set_mode(Mode::form(Form::append_log(into_arguments(scope))));
        Ok(())
    }

    pub(in crate::tui) fn write_on_task(&mut self, write: TaskWrite) -> Result<()> {
        let target = self.take_target()?;
        let record = target.record;
        let project = Some(target.project);
        if write == TaskWrite::Add {
            self.create_task(project, record)
        } else {
            self.open_task_write(write, project, &record)
        }
    }

    pub(super) fn create_task(&mut self, project: Option<String>, parent: Value) -> Result<()> {
        let options: Vec<_> = self
            .projects
            .iter()
            .filter(|path| self.project_error(path).is_none())
            .cloned()
            .collect();
        let choose = project.is_none();
        let project = project
            .or_else(|| options.first().cloned())
            .context("Choose a project first")?;
        let mut form = Form::create(
            &project,
            self.label(&project),
            owner_id(&parent).as_str(),
            &parent,
        );
        if choose {
            form.title = "New task".into();
            form.fields.insert(
                0,
                crate::tui::form::Field::text("project", "Project", &project, true)
                    .choice(options.iter())
                    .with_hint("←→ change"),
            );
        }
        self.set_mode(Mode::form(form));
        Ok(())
    }

    pub(super) fn open_task_write(
        &mut self,
        write: TaskWrite,
        project: Option<String>,
        record: &Value,
    ) -> Result<()> {
        self.request_task_write(TaskWriteRequest::Form(write), project, record)
    }

    pub(in crate::tui) fn open_link_choices(&mut self) -> Result<()> {
        let target = self.take_target()?;
        self.request_task_write(
            TaskWriteRequest::Unlink,
            Some(target.project),
            &target.record,
        )
    }

    fn request_task_write(
        &mut self,
        write: TaskWriteRequest,
        project: Option<String>,
        record: &Value,
    ) -> Result<()> {
        let project = project.context("Choose a project first")?;
        let task = owner_id(record).as_str().context("Select a task first")?;
        let scope = json!({"project":project,"task":task});
        let pending = Pending::Prepare {
            write,
            scope: scope.clone(),
        };
        let projects = match write {
            TaskWriteRequest::Form(TaskWrite::Move) => self
                .projects
                .iter()
                .filter(|path| self.project_error(path).is_none())
                .cloned()
                .collect(),
            TaskWriteRequest::Form(TaskWrite::Link) => vec![project],
            _ => Vec::new(),
        };
        self.request(
            pending,
            Query::TaskWriteDetails {
                write,
                scope: into_arguments(scope),
                projects,
            },
        );
        Ok(())
    }

    pub(super) fn prepare_task_form(
        &mut self,
        write: TaskWriteRequest,
        scope: Value,
        details: TaskWriteDetails,
    ) -> Result<()> {
        let TaskWriteDetails {
            record,
            branch,
            candidates,
            passes,
            unlisted_passes,
            flows,
            archive,
            links,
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
        let archived = record["historical"] == true
            || record["archived"] == true
            || record["ancestor_historical"] == true;
        ensure!(
            matches!(write, TaskWriteRequest::Form(TaskWrite::Restore)) || !archived,
            "Archived tasks are read-only"
        );
        let write = match write {
            TaskWriteRequest::Form(write) => write,
            TaskWriteRequest::Unlink => {
                ensure!(!links.is_empty(), "This task has no links.");
                self.set_actions(Some(0));
                self.link_choices = Some(LinkChoices {
                    project: project.into(),
                    owner: record,
                    links,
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
        }
        let mut form = Form::for_task(write, into_arguments(scope.clone()), record)?;
        let task = form.task.as_mut().expect("task form");
        let descendants = branch
            .iter()
            .filter(|row| row["id"] != scope["task"])
            .count();
        if descendants > 0 {
            let noun = if descendants == 1 {
                "descendant"
            } else {
                "descendants"
            };
            form.title
                .push_str(&format!(" and its {descendants} {noun}"));
        }
        task.branch = branch;
        task.candidates = candidates;
        match write {
            TaskWrite::Move => {
                let mut projects: Vec<_> = self
                    .projects
                    .iter()
                    .filter(|path| self.project_error(path).is_none())
                    .map(|path| (path.clone(), self.label(path).to_owned()))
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
                let flows = flows
                    .iter()
                    .filter(|flow| {
                        crate::tui::service::is_active_flow(flow)
                            && (flow["task_id"] == scope["task"]
                                || task.branch.iter().any(|row| row["id"] == flow["task_id"]))
                    })
                    .map(|flow| flow["task_id"].as_str().context("Missing flow task ID"))
                    .collect::<Result<Vec<_>>>()?;
                if !flows.is_empty() {
                    task.blockers
                        .push(format!("Open flows in this branch: {}.", flows.join(", ")));
                    task.blockers
                        .push("Agents close flows over MCP or the CLI.".into());
                }
            }
            TaskWrite::Restore => {
                if let Some(event) = archive {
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
                    let actor = if crate::tui::app::event_author(&event)["kind"] == "owner" {
                        "You".into()
                    } else {
                        author_label(crate::tui::app::event_author(&event))
                    };
                    let age = event["recorded_at"]
                        .as_str()
                        .and_then(|time| time.parse().ok())
                        .map_or_else(String::new, |time| {
                            format!(" {}", crate::tui::time::age(time, jiff::Timestamp::now()))
                        });
                    form.subtitle = Some(format!(
                        "Archived as {disposition} by {actor}{age}. It returns as {prior}."
                    ));
                } else {
                    form.subtitle = Some("It returns as Closed.".into());
                }
            }
            _ => {}
        }
        if write == TaskWrite::Status
            && let Some(inspector) = &mut self.inspector
            && inspector.tab != super::TaskTab::Work
        {
            inspector.tab = super::TaskTab::Work;
            inspector.index = 0;
            inspector.scroll = 0;
            self.reload_inspector();
        }
        self.set_mode(Mode::form(form));
        Ok(())
    }

    pub(in crate::tui) fn link_choices(&self) -> Option<&LinkChoices> {
        self.link_choices.as_ref()
    }

    pub(in crate::tui) fn select_link_choice(&mut self, index: usize) {
        self.link_choices.as_mut().expect("link choices").selected = index;
    }

    pub(in crate::tui) fn choose_link(&mut self) {
        let choices = self.link_choices.as_ref().expect("link choices");
        self.confirm_remove_link(choices.links[choices.selected].clone());
    }

    pub(in crate::tui) fn link_confirmation(&self) -> &LinkConfirmation {
        self.link_confirmation
            .as_ref()
            .expect("remove-link confirmation")
    }

    pub(in crate::tui) fn confirm_remove_link(&mut self, link: Value) {
        let (project, owner) = match (&self.link_choices, &self.inspector) {
            (Some(choices), _) => (&choices.project, &choices.owner),
            (None, Some(task)) => (&task.project, &task.record),
            (None, None) => unreachable!("link removal requires a picker or a selected link"),
        };
        let revision = if link["source"] == owner["id"] {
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
            && !rows.iter().any(|row| {
                ["source", "target", "relation"]
                    .iter()
                    .all(|key| row[*key] == confirmation.link[*key])
            })
        {
            self.close_remove_link();
            if self.link_choices.is_some() {
                self.set_actions(None);
            }
        }
    }

    pub(in crate::tui) fn toggle_unlink_code(&mut self) {
        let confirmation = self
            .link_confirmation
            .as_mut()
            .expect("remove-link confirmation");
        confirmation.show_code = !confirmation.show_code;
    }

    pub(in crate::tui) fn submit_unlink(&mut self) -> Result<()> {
        if self.refuse_offline_write() {
            return Ok(());
        }
        let confirmation = self
            .link_confirmation
            .as_mut()
            .expect("remove-link confirmation");
        confirmation.refusal = None;
        confirmation.show_code = false;
        if let Some(revision) = confirmation.revision {
            let mut args = into_arguments(json!({
                "project":confirmation.project, "task":confirmation.link["source"],
                "targets":[confirmation.link["target"]], "relation":confirmation.link["relation"],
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
            let scope = json!({"project":confirmation.project,"task":confirmation.link["source"]});
            self.call(Pending::UnlinkSource, "task_show", scope);
        }
        Ok(())
    }

    pub(super) fn unlink_source_read(&mut self, source: &Value) -> Result<()> {
        let confirmation = self
            .link_confirmation
            .as_mut()
            .expect("remove-link confirmation");
        ensure!(
            source["id"] == confirmation.link["source"]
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
        let confirmation = self
            .link_confirmation
            .as_mut()
            .expect("remove-link confirmation");
        confirmation.refusal = Some(Refusal::from_error(error));
        confirmation.show_code = false;
    }

    pub(super) fn link_removed(&mut self) {
        let confirmation = self
            .link_confirmation
            .take()
            .expect("remove-link confirmation");
        let peer = link_peer(&confirmation.link, &confirmation.owner)
            .as_str()
            .expect("link peer");
        let relation = link_relation(&confirmation.link, &confirmation.owner).to_lowercase();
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
        let actor = if author["kind"] == "owner" {
            "You".into()
        } else {
            author_label(&author)
        };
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
            self.draft_request = None;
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
        let write = form.task.as_ref().expect("task form").write;
        if matches!(write, TaskWrite::Edit | TaskWrite::Status) {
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
        self.draft_request = None;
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
                self.invalidate_lists();
                let mut record = data.clone();
                record["project"] = scope["project"].clone();
                self.start_inspector(record)?;
                self.toast(format!("Created {id}."));
                return Ok(());
            }
            TaskWrite::Move if data["mapping"].is_array() => {
                let project = data["project"]
                    .as_str()
                    .or_else(|| data["mapping"][0]["destination_project"].as_str())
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
                self.invalidate_lists();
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
            self.invalidate_lists();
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
