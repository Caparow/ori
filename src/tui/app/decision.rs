use super::{App, Layer, Mode, Pending, Query, View, owner_id, task_label};
use crate::operations::into_arguments;
use crate::tui::form::FormKind;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

pub(in crate::tui) struct AnswerReview {
    pub answer: String,
    pub scroll: u16,
    pub viewport: super::TextViewport,
    pub form: super::Form,
}

pub(in crate::tui) struct SubmittedAnswer {
    pub choice: String,
    pub reason: Option<String>,
}

impl App {
    pub(in crate::tui) fn option_delta(&self, delta: isize) -> isize {
        if delta.unsigned_abs() == 10 {
            delta.signum() * self.visible_options.max(1) as isize
        } else {
            delta
        }
    }

    fn decision_scope(&self) -> Value {
        json!({"project":self.loc.project, "task":owner_id(&self.loc.owner)})
    }

    pub(super) fn request_decision(&mut self, pending: Pending) {
        self.request(
            pending,
            Query::Decision(into_arguments(self.decision_scope())),
        );
    }

    pub(in crate::tui) fn can_answer_decision(&self) -> bool {
        self.loc.owner["resolution"] == "open" && !super::task_write::is_archived(&self.loc.owner)
    }

    pub(super) fn accept_decision(&mut self, mut decision: Value) -> Result<()> {
        ensure!(
            owner_id(&decision) == owner_id(&self.loc.owner),
            "Daemon returned a different decision"
        );
        let first = !self.view_loaded();
        let same_revision = self.loc.owner["revision"] == decision["revision"];
        if !same_revision {
            self.decision_context = None;
        }
        if (first || !same_revision || !self.refresh.building_list_refresh)
            && !self.decision_expanded
            && decision["resolution"] == "answered"
        {
            self.position_chosen = true;
        }
        decision["detail_loaded"] = true.into();
        self.loc.owner = decision;
        if self.loc.owner["resolution"] == "answered"
            && matches!(&self.mode, Mode::Form(form) if form.kind == FormKind::Answer && !form.dirty())
        {
            self.set_mode(Mode::Browse);
        }
        self.rows.clear();
        if self.can_answer_decision() {
            for (i, option) in self.loc.owner["options"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                self.rows.push(json!({"title": option, "option":i}));
            }
            if first && (self.rows.is_empty() || self.submission.quick_answer) {
                self.write_decision()?;
            }
        }
        self.loc.index = self.loc.index.min(self.rows.len().saturating_sub(1));
        Ok(())
    }

    fn answer_args(&self) -> Value {
        let mut args = self.decision_scope();
        args["author"] = json!({"kind":"owner"});
        args["if_revision"] = self.loc.owner["revision"].clone();
        args
    }

    pub(super) fn choose_decision(&mut self, row: &Value) -> Result<()> {
        ensure!(
            !self.busy() && self.can_answer_decision(),
            "Decision is read-only"
        );
        let index = row["option"].as_u64().context("Missing option number")?;
        let answer = row["title"]
            .as_str()
            .context("Missing selected answer")?
            .into();
        let mut args = self.answer_args();
        args["answer"] = (index + 1).into();
        let mut form = super::Form::decision_answer(into_arguments(args), false);
        if let Some(reason) = self.submission.reason.take() {
            form.fields[0].input = reason;
        }
        self.submission.review = Some(AnswerReview {
            answer,
            scroll: 0,
            viewport: Default::default(),
            form,
        });
        self.set_layer(Layer::Review, true);
        Ok(())
    }

    pub(in crate::tui) fn reopen_decision(&mut self) -> Result<()> {
        let (project, record) = if self.loc.view == View::Decision {
            (
                self.loc.project.clone().context("Missing project")?,
                self.loc.owner.clone(),
            )
        } else {
            let target = self.target().context("Select a decision")?;
            (target.project, target.record)
        };
        ensure!(
            record["resolution"] == "answered" && !super::task_write::is_archived(&record),
            "Decision is read-only"
        );
        let revision = record["revision"]
            .as_u64()
            .context("Missing decision revision")?;
        self.set_mode(Mode::form(super::Form::reopen(into_arguments(json!({"project":project,"task":owner_id(&record),"author":{"kind":"owner"},"if_revision":revision})))));
        Ok(())
    }

    pub(in crate::tui) fn write_decision(&mut self) -> Result<()> {
        if self.loc.view != View::Decision {
            let target = self.target().context("Select a decision")?;
            ensure!(
                target.decision() && !target.archived(),
                "Select an open decision"
            );
            self.location(View::Decision, Some(target.project), target.record);
            self.submission.quick_answer = true;
            return Ok(());
        }
        ensure!(
            !self.busy() && self.can_answer_decision(),
            "Decision is read-only"
        );
        let mut form = super::Form::decision_answer(into_arguments(self.answer_args()), true);
        if let Some(reason) = self.submission.reason.take() {
            form.fields[1].input = reason;
        }
        self.set_mode(Mode::form(form));
        Ok(())
    }

    pub(in crate::tui) fn confirm_answer(&mut self) -> Result<()> {
        if self.refuse_offline_write() {
            return Ok(());
        }
        let review = self.review_mut();
        let answer = review.answer.clone();
        let args = review.form.arguments()?;
        self.send_answer(answer, args);
        Ok(())
    }

    pub(super) fn send_answer(&mut self, choice: String, args: serde_json::Map<String, Value>) {
        let reason = args
            .get("reason")
            .and_then(Value::as_str)
            .map(str::to_owned);
        self.call(
            Pending::Answer(SubmittedAnswer { choice, reason }),
            "task_answer",
            Value::Object(args),
        );
    }

    pub(in crate::tui) fn toggle_decision_context(&mut self) {
        if self.busy() {
            return;
        }
        self.decision_expanded = !self.decision_expanded;
        self.scroll = 0;
        self.position_chosen = !self.decision_expanded;
        self.load_decision_context();
    }

    pub(in crate::tui) fn decision_context(&self) -> Option<&str> {
        self.decision_context.as_ref()?.as_ref().ok()?.as_str()
    }

    pub(super) fn decision_context_error(&self) -> Option<&str> {
        match &self.decision_context {
            Some(Err(message))
                if self.decision_expanded
                    && !matches!(self.pending, Some(Pending::DecisionContext)) =>
            {
                Some(message)
            }
            _ => None,
        }
    }

    pub(super) fn load_decision_context(&mut self) {
        if self.decision_expanded && !matches!(self.decision_context, Some(Ok(_))) {
            self.request(
                Pending::DecisionContext,
                Query::DecisionContext {
                    owner: into_arguments(self.decision_scope()),
                    record: self.loc.owner.clone(),
                },
            );
        }
    }

    pub(in crate::tui) fn open_decision_owner(&mut self) -> Result<()> {
        let task = self.loc.owner["parent"].as_str().context("No task owner")?;
        self.start_inspector(json!({"project":self.loc.project,"id":task}))
    }

    pub(super) fn saved_answer(&mut self, choice: &str) {
        let task = task_label(&self.loc.owner);
        self.close_review();
        self.set_mode(Mode::Browse);
        self.deferred = None;
        self.refresh.draft_request = None;
        self.mark_trees_dirty();
        self.back();
        self.toast(format!("Recorded “{choice}” for {task}."));
    }

    pub(super) fn answer_conflict(&mut self, latest: Value, answer: SubmittedAnswer) -> Result<()> {
        if latest["resolution"] == "answered" {
            self.accept_decision(latest)?;
            self.close_review();
            self.set_mode(Mode::Browse);
            self.answer_conflict = Some(answer);
            self.deferred = None;
            self.refresh.draft_request = None;
        } else {
            self.deferred = Some("The question changed. Your draft is kept.".into());
        }
        Ok(())
    }

    pub(super) fn reset_decision_display(&mut self) {
        self.decision_expanded = false;
        self.decision_context = None;
    }
}
