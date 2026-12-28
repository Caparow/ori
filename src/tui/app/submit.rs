use super::*;

#[derive(Default)]
pub(super) struct Submission {
    pub(super) quick_answer: bool,
    pub(super) review: Option<AnswerReview>,
    pub(super) reason: Option<crate::tui::form::Editor>,
}

impl App {
    pub fn review(&self) -> &AnswerReview {
        self.submission.review.as_ref().expect("review layer")
    }

    pub fn review_mut(&mut self) -> &mut AnswerReview {
        self.submission.review.as_mut().expect("review layer")
    }

    pub fn close_review(&mut self) -> Option<AnswerReview> {
        if self.submission.review.is_some() {
            self.cancel_draft_reads();
        }
        self.set_layer(Layer::Review, false);
        self.submission.review.take()
    }

    pub(super) fn cancel_draft_reads(&mut self) {
        if matches!(
            self.pending,
            Some(Pending::Rebase | Pending::RebaseDecision | Pending::AnswerConflict(_))
        ) {
            self.discard_pending();
            self.status.clear();
        }
        self.deferred = None;
        self.refresh.draft_request = None;
    }

    pub fn preparing(&self) -> bool {
        matches!(self.pending, Some(Pending::Prepare { .. }))
    }

    pub fn cancel_prepare(&mut self) {
        if self.preparing() {
            self.discard_pending();
            self.status.clear();
        }
    }
    pub fn saving(&self) -> bool {
        matches!(
            self.pending,
            Some(
                Pending::Form
                    | Pending::Answer(_)
                    | Pending::TimelineFilter {
                        from_form: true,
                        ..
                    }
                    | Pending::UnlinkSource
                    | Pending::Unlink
                    | Pending::EditLatest(_)
            )
        )
    }
    fn apply_timeline_filter(&mut self, mut filter: serde_json::Map<String, Value>) -> Result<()> {
        let project = if let Some(project) = filter.remove("project") {
            let path = project.as_str().expect("timeline project");
            ensure!(
                self.projects.iter().any(|p| p == path),
                "Project is no longer registered."
            );
            Some(path.to_owned())
        } else {
            self.loc.project.clone()
        };
        if let Some(task) = filter.remove("task") {
            let task = task.as_str().expect("task filter").trim();
            if !task.is_empty() {
                ensure!(project.is_some(), "{TIMELINE_TASK_SCOPE}");
                filter.insert("task".into(), task.into());
            }
        }
        let bound = |key: &str, label: &str| {
            filter
                .get(key)
                .map(|value| value.as_str().expect("period filter").trim())
                .filter(|input| !input.is_empty())
                .map(|input| {
                    self.time
                        .parse_period(input)
                        .with_context(|| format!("Period {label}"))
                })
                .transpose()
        };
        let since = bound("since", "from")?;
        let until = bound("until", "to")?;
        if let (Some(since), Some(until)) = (since, until) {
            ensure!(since < until, "Start time must precede end time");
        }
        for (key, bound) in [("since", since), ("until", until)] {
            filter.remove(key);
            if let Some(bound) = bound {
                filter.insert(key.into(), bound.to_string().into());
            }
        }
        self.request_timeline_filter(project, Value::Object(filter), true);
        Ok(())
    }

    pub fn submit(&mut self) -> Result<()> {
        let local = matches!(
            &self.mode,
            Mode::Form(form) if matches!(form.kind, FormKind::TimelineFilter | FormKind::TaskFilters)
        );
        if self.saving() || !local && self.refuse_offline_write() {
            return Ok(());
        }
        let Mode::Form(form) = &mut self.mode else {
            return Ok(());
        };
        if form.blocked() || form.conflict().is_some() {
            return Ok(());
        }
        if (form.is_write(TaskWrite::Move) || form.is_write(TaskWrite::Edit)) && !form.dirty() {
            self.set_mode(Mode::Browse);
            return Ok(());
        }
        let args = match form.arguments() {
            Ok(args) => args,
            Err(error) => {
                form.refuse(&error);
                return Ok(());
            }
        };
        if let Some(task) = &form.task
            && task.write == TaskWrite::Move
            && args.get("to_project").is_none()
            && args.get("parent").and_then(Value::as_str) == task.record["parent"].as_str()
        {
            self.set_mode(Mode::Browse);
            return Ok(());
        }
        form.error.clear();
        form.refusal = None;
        form.show_code = false;
        let name = match form.kind {
            FormKind::TaskFilters => {
                self.set_mode(Mode::Browse);
                self.apply_task_filters(args);
                return Ok(());
            }
            FormKind::TimelineFilter => {
                if let Err(error) = self.apply_timeline_filter(args) {
                    let Mode::Form(form) = &mut self.mode else {
                        unreachable!("timeline filter form");
                    };
                    form.refuse(&error);
                }
                return Ok(());
            }
            FormKind::Answer => {
                let choice = args["answer"]
                    .as_str()
                    .context("Enter an answer")?
                    .to_owned();
                self.send_answer(choice, args);
                return Ok(());
            }
            FormKind::SaveCopy => {
                self.request(Pending::Form, Query::SaveCopy(args));
                return Ok(());
            }
            FormKind::Task => form.task.as_ref().expect("task form").write.operation(),
            FormKind::Register => "project_add",
            FormKind::Reopen => "task_reopen",
            FormKind::AppendLog => "task_log",
        };
        self.request(
            Pending::Form,
            Query::Operation {
                name: name.into(),
                args,
                edit_fields: None,
            },
        );
        Ok(())
    }
    pub fn request_reload(&mut self) {
        if self.busy() {
            return;
        }
        if self.deferred.is_some()
            && (self.submission.review.is_some()
                || matches!(&self.mode, Mode::Form(form) if form.kind == FormKind::Answer))
        {
            self.request_decision(Pending::RebaseDecision);
            return;
        }
        if let Mode::Form(form) = &self.mode
            && (!form.error.is_empty() || self.deferred.is_some())
        {
            let scope = form.reload_scope();
            if let Some(task) = &form.task
                && matches!(
                    task.write,
                    TaskWrite::Move | TaskWrite::Archive | TaskWrite::Restore
                )
            {
                let project = scope["project"].as_str().expect("task project");
                self.request_task_write(
                    TaskWriteRequest::Form(task.write),
                    project.into(),
                    &task.record.clone(),
                )
                .expect("prepared task");
            } else if scope["task"].is_string()
                && (form.task.is_some() || form.kind == FormKind::AppendLog)
            {
                self.call(
                    Pending::Rebase,
                    "task_show",
                    json!({"task":scope["task"],"project":scope["project"]}),
                );
            }
        }
    }
    pub fn discard_form(&mut self) {
        self.set_layer(Layer::Discard, false);
        self.close_review();
        self.submission.reason = None;
        self.leave_form();
        self.toast("Draft discarded");
    }
    pub(super) fn leave_form(&mut self) {
        let written_only = matches!(&self.mode, Mode::Form(form) if form.kind == FormKind::Answer)
            && (self.rows.is_empty() || self.submission.quick_answer);
        self.set_mode(Mode::Browse);
        self.deferred = None;
        self.refresh.draft_request = None;
        self.status.clear();
        if written_only {
            self.back();
        }
    }
    pub(super) fn accept_submission(&mut self, pending: Pending, reply: Reply) {
        match (pending, reply) {
            (Pending::UnlinkSource, Reply::Data(source)) => {
                if let Err(error) = self.unlink_source_read(&source) {
                    self.refuse_unlink(&error);
                }
            }
            (Pending::Unlink, Reply::Data(_)) => self.link_removed(),
            (Pending::AnswerConflict(answer), Reply::Data(latest)) => {
                if let Err(error) = self.answer_conflict(latest, answer) {
                    self.error(error.to_string());
                }
            }
            (Pending::RebaseDecision, Reply::Data(latest)) => {
                let option_changed = self.submission.review.is_some()
                    && self.loc.owner["options"] != latest["options"];
                if latest["resolution"] == "answered" {
                    let (choice, reason) = if let Some(review) = &self.submission.review {
                        (&review.answer, &review.form.fields[0].input.value)
                    } else if let Mode::Form(form) = &self.mode {
                        (&form.fields[0].input.value, &form.fields[1].input.value)
                    } else {
                        unreachable!("answer draft")
                    };
                    let answer = SubmittedAnswer {
                        choice: choice.clone(),
                        reason: (!reason.is_empty()).then(|| reason.clone()),
                    };
                    if let Err(error) = self.answer_conflict(latest, answer) {
                        self.error(error.to_string());
                    }
                    return;
                }
                let task = task_label(&latest);
                if let Err(error) = self.accept_decision(latest) {
                    self.error(error.to_string());
                    return;
                }
                if option_changed {
                    let review = self.close_review().expect("answer review");
                    if review.form.dirty() {
                        self.submission.reason = Some(review.form.fields[0].input.clone());
                    }
                    if self.rows.is_empty()
                        && self.can_answer_decision()
                        && let Err(error) = self.write_decision()
                    {
                        self.error(error.to_string());
                    }
                    self.toast("Options changed. Choose a new answer.");
                    return;
                }
                if let Mode::Form(form) = &mut self.mode {
                    form.keep_guard(&self.loc.owner);
                }
                if let Some(review) = &mut self.submission.review {
                    review.form.keep_guard(&self.loc.owner);
                }
                self.deferred = None;
                self.toast(format!("Reloaded {task}. Your draft was kept."));
            }
            (Pending::Rebase, Reply::Data(latest)) => self.reload_task_form(latest),
            (Pending::EditLatest(changed), Reply::EditLatest(data)) => {
                self.resolve_edit_conflict(&changed, data);
            }
            (Pending::Answer(answer), Reply::Data(_)) => self.saved_answer(&answer.choice),
            (Pending::Form, Reply::Data(data)) => {
                let Mode::Form(form) = self.set_mode(Mode::Browse) else {
                    return;
                };
                self.deferred = None;
                self.refresh.draft_request = None;
                if form.task.is_some() {
                    if let Err(error) = self.task_written(*form, data) {
                        self.error(format!("{error:#}"));
                    }
                    return;
                }
                if form.kind == FormKind::SaveCopy {
                    self.toast("Copy saved.");
                    return;
                }
                self.mark_trees_dirty();
                if form.kind == FormKind::Register
                    && let Some(path) = data["project"].as_str()
                {
                    let mut projects = std::mem::take(&mut self.projects);
                    projects.push(path.into());
                    self.set_projects(projects);
                    self.toast(format!("Registered {path}."));
                    self.retry();
                    self.project(path.into());
                } else if form.kind == FormKind::AppendLog {
                    self.toast("Log entry appended.");
                    if self.inspector.is_some() {
                        self.reload_inspector();
                    }
                } else if form.kind == FormKind::Reopen {
                    self.toast("Decision reopened.");
                    self.load(false);
                } else {
                    self.error(format!("Unexpected response to {}", form.title));
                }
            }
            _ => self.error("Unexpected response from daemon"),
        }
    }
}
