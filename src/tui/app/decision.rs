use super::{App, Layer, Mode, Pending, Query, View, owner_id, task_label};
use crate::operations::into_arguments;
use crate::tui::form::FormKind;
use anyhow::{Context, Result, ensure};
use serde_json::{Value, json};

pub(in crate::tui) struct AnswerReview {
    pub answer: String,
    pub form: super::Form,
}

impl App {
    pub(in crate::tui) fn grouped_decisions<'a>(
        &'a self,
        rows: &'a [Value],
    ) -> Vec<(&'a str, Vec<usize>)> {
        let mut groups: Vec<(&str, Vec<usize>)> = Vec::new();
        let mut positions = std::collections::HashMap::new();
        for (index, row) in rows.iter().enumerate() {
            let project = row["project"]
                .as_str()
                .or(self.loc.project.as_deref())
                .unwrap_or("");
            let position = *positions.entry(project).or_insert_with(|| {
                let index = groups.len();
                groups.push((project, Vec::new()));
                index
            });
            groups[position].1.push(index);
        }
        groups.sort_by_key(|(project, _)| {
            self.projects
                .iter()
                .position(|tab| tab == project)
                .unwrap_or(usize::MAX)
        });
        groups
    }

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
        self.loc.owner["resolution"] == "open"
            && self.loc.owner["ancestor_historical"] != true
            && self.loc.owner["archived"] != true
            && self.loc.owner["historical"] != true
    }

    pub(super) fn accept_decision(&mut self, mut decision: Value) -> Result<()> {
        ensure!(
            owner_id(&decision) == owner_id(&self.loc.owner),
            "Daemon returned a different decision"
        );
        let first = self.loc.owner["detail_loaded"] != true;
        let same_revision = self.loc.owner["revision"] == decision["revision"];
        for key in ["asker", "created_at", "answered_at", "parent_title", "root"] {
            if decision[key].is_null() && (same_revision || key != "answered_at") {
                decision[key] = self.loc.owner[key].clone();
            }
        }
        if !same_revision {
            self.decision_context = None;
        }
        if (first || !same_revision || !self.building_list_refresh)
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
            if first && (self.rows.is_empty() || self.quick_answer) {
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
        self.review = Some(AnswerReview {
            answer,
            form: super::Form::decision_answer(into_arguments(args), false),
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
            record["resolution"] == "answered"
                && record["archived"] != true
                && record["ancestor_historical"] != true
                && record["historical"] != true,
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
            self.quick_answer = true;
            return Ok(());
        }
        ensure!(
            !self.busy() && self.can_answer_decision(),
            "Decision is read-only"
        );
        self.set_mode(Mode::form(super::Form::decision_answer(
            into_arguments(self.answer_args()),
            true,
        )));
        Ok(())
    }

    pub(in crate::tui) fn confirm_answer(&mut self) -> Result<()> {
        if self.refuse_offline_write() {
            return Ok(());
        }
        let review = self.review_mut();
        let answer = review.answer.clone();
        let args = review.form.arguments()?;
        self.call(
            Pending::Answer { choice: answer },
            "task_answer",
            Value::Object(args),
        );
        Ok(())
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

    pub(super) fn load_decision_context(&mut self) {
        if self.decision_expanded && self.decision_context.is_none() {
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
        self.draft_request = None;
        self.invalidate_lists();
        self.back();
        self.toast(format!("Recorded “{choice}” for {task}."));
    }

    pub(super) fn answer_conflict(&mut self, latest: Value, choice: String) -> Result<()> {
        if latest["resolution"] == "answered" {
            self.accept_decision(latest)?;
            self.close_review();
            self.set_mode(Mode::Browse);
            self.answer_conflict = Some(choice);
            self.deferred = None;
            self.draft_request = None;
        } else {
            self.deferred = Some("The question changed. Your draft is kept.".into());
        }
        Ok(())
    }

    pub(super) fn reset_decision_display(&mut self) {
        if self.loc.view != View::Decision {
            self.decision_expanded = false;
            self.decision_context = None;
        }
    }
}
