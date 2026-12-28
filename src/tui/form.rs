pub(super) use super::model::{LINK_TYPES, TaskWrite, link_relation, link_text};
mod task;
pub(super) use task::statuses;

use super::time::LocalTime;
use crate::presentation::TIMELINE_GROUPS;

use anyhow::{Context, Result, ensure};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use jiff::Timestamp;
use serde_json::{Map, Value, json};
use std::time::{SystemTime, UNIX_EPOCH};
pub(super) use task::{MoveResult, TaskForm, disposition_label, status_choice};

use ratatui::{style::Style, text::Span};
use std::ops::Range;
use unicode_width::UnicodeWidthStr;

pub(super) fn choice_hint() -> String {
    let change = crate::tui::command::hints::HintId::Change.spec();
    format!("{} {}", change.help_key, change.label)
}

struct Unit {
    start: usize,
    width: usize,
}

fn units(value: &str) -> Vec<Unit> {
    let mut result = Vec::new();
    let mut offset = 0;
    for part in value.split_inclusive(char::is_control) {
        let control = part.chars().next_back().filter(|c| c.is_control());
        let text = &part[..part.len() - control.map_or(0, char::len_utf8)];
        for grapheme in Span::raw(text).styled_graphemes(Style::default()) {
            result.push(Unit {
                start: offset,
                width: grapheme.symbol.width(),
            });
            offset += grapheme.symbol.len();
        }
        if let Some(c) = control {
            result.push(Unit {
                start: offset,
                width: 1,
            });
            offset += c.len_utf8();
        }
    }
    result
}

pub(super) fn visual_lines(value: &str, width: u16) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let width = usize::from(width);
    let mut offset = 0;
    for line in value.split('\n') {
        let chars = units(line);
        let mut start = 0;
        while start < chars.len() && width != 0 {
            let mut cells = 0;
            let mut space = None;
            let mut end = start;
            while end < chars.len() {
                let unit = &chars[end];
                if end > start && cells + unit.width > width {
                    break;
                }
                cells += unit.width;
                end += 1;
                if line[unit.start..].starts_with([' ', '\t']) {
                    space = Some(end);
                }
            }
            if end == chars.len() {
                break;
            }
            end = space.unwrap_or(end);
            lines.push(offset + chars[start].start..offset + chars[end].start);
            start = end;
        }
        lines.push(offset + chars.get(start).map_or(0, |c| c.start)..offset + line.len());
        offset += line.len() + 1;
    }
    lines
}
#[derive(Default, Clone)]
pub(super) struct Editor {
    pub value: String,
    pub cursor: usize,
    preferred_col: Option<usize>,
}
impl Editor {
    pub fn from(value: &str) -> Self {
        Self {
            value: value.to_owned(),
            cursor: value.len(),
            preferred_col: None,
        }
    }
    pub fn insert(&mut self, text: &str) {
        self.preferred_col = None;
        self.replace(self.cursor..self.cursor, text);
    }

    fn replace(&mut self, range: Range<usize>, text: &str) {
        let offset = range.start + text.len();
        self.value.replace_range(range, text);
        self.cursor = if offset == self.value.len() {
            offset
        } else {
            units(&self.value)
                .into_iter()
                .find(|unit| unit.start >= offset)
                .map_or(self.value.len(), |unit| unit.start)
        };
    }

    pub fn move_vertical(&mut self, delta: isize, width: u16) {
        let lines = visual_lines(&self.value, width);
        let index = lines.partition_point(|line| line.start <= self.cursor) - 1;
        let column = *self.preferred_col.get_or_insert_with(|| {
            units(&self.value[lines[index].start..self.cursor])
                .iter()
                .map(|u| u.width)
                .sum()
        });
        let Some(target) = index.checked_add_signed(delta).and_then(|i| lines.get(i)) else {
            self.cursor = if delta < 0 { 0 } else { self.value.len() };
            return;
        };
        let wrapped = target.end < self.value.len() && self.value.as_bytes()[target.end] != b'\n';
        let mut cells = 0;
        self.cursor = target.start;
        for unit in units(&self.value[target.clone()]) {
            self.cursor = target.start + unit.start;
            cells += unit.width;
            if cells > column {
                return;
            }
        }
        if !wrapped {
            self.cursor = target.end;
        }
    }

    pub fn key(&mut self, key: KeyEvent) {
        self.preferred_col = None;
        let chars = units(&self.value);
        let index = chars.partition_point(|u| u.start < self.cursor);
        let prev = chars.get(index.wrapping_sub(1)).map_or(0, |u| u.start);
        let next = chars.get(index + 1).map_or(self.value.len(), |u| u.start);
        match key.code {
            KeyCode::Char('u') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                *self = Self::default()
            }
            KeyCode::Char(c)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.insert(&c.to_string())
            }
            KeyCode::Left => self.cursor = prev,
            KeyCode::Right => self.cursor = next,
            KeyCode::Home => {
                self.cursor = self.value[..self.cursor].rfind('\n').map_or(0, |i| i + 1)
            }
            KeyCode::End => {
                self.cursor += self.value[self.cursor..]
                    .find('\n')
                    .unwrap_or(self.value.len() - self.cursor)
            }
            KeyCode::Backspace => self.replace(prev..self.cursor, ""),
            KeyCode::Delete => self.replace(self.cursor..next, ""),
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum FieldKind {
    Text,
    Multiline,
    Choice,
    Disclosure,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Focus {
    Field(usize),
    Refusal,
}

enum ArgumentMapping {
    Fields,
    Register,
    Timeline(Vec<(String, String)>),
    Update,
}
pub(super) const TIMELINE_TASK_SCOPE: &str = "Open a project to filter by task ID.";

pub(super) fn timeline_groups(filter: &Value) -> Vec<&'static str> {
    TIMELINE_GROUPS
        .iter()
        .filter_map(|group| {
            filter
                .get("groups")
                .map_or(group.default, |groups| {
                    groups
                        .as_array()
                        .expect("timeline groups")
                        .iter()
                        .any(|selected| selected == group.key)
                })
                .then_some(group.key)
        })
        .collect()
}

pub(super) fn timeline_categories(groups: &[&str]) -> String {
    let names = TIMELINE_GROUPS
        .iter()
        .filter(|group| group.key != "logs" && groups.contains(&group.key))
        .map(|group| group.label.to_lowercase())
        .collect::<Vec<_>>();
    if groups.is_empty() {
        "none".into()
    } else if names.is_empty() {
        "logs".into()
    } else {
        names.join(", ")
    }
}

const TIMELINE_EVENT_OFF: &str = "Off";
const TIMELINE_EVENT_ON: &str = "On";

fn set_groups(filter: &mut Map<String, Value>, groups: &[&str]) {
    if TIMELINE_GROUPS
        .iter()
        .all(|group| groups.contains(&group.key) == group.default)
    {
        filter.remove("groups");
    } else {
        filter.insert("groups".into(), json!(groups));
    }
}

pub(super) fn toggle_logs(filter: &mut Value) {
    let mut groups = timeline_groups(filter);
    if groups.contains(&"logs") {
        groups.retain(|key| *key != "logs");
    } else {
        groups.push("logs");
    }
    set_groups(filter.as_object_mut().expect("timeline filters"), &groups);
}

pub(super) struct Field {
    pub(super) key: String,
    pub label: String,
    pub required: bool,
    choices: Vec<String>,
    pub kind: FieldKind,
    pub hint: Option<String>,
    initial: String,
    pub input: Editor,
}
impl Field {
    pub fn multiline(&self) -> bool {
        self.kind == FieldKind::Multiline
    }

    pub fn text(key: &str, label: &str, initial: &str, required: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            required,
            choices: Vec::new(),
            kind: FieldKind::Text,
            hint: None,
            initial: initial.into(),
            input: Editor::from(initial),
        }
    }

    pub fn choice(mut self, choices: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.kind = FieldKind::Choice;
        self.choices = choices.into_iter().map(Into::into).collect();
        assert!(!self.choices.is_empty(), "choice field requires choices");
        self
    }

    fn with_multiline(mut self) -> Self {
        self.kind = FieldKind::Multiline;
        self
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum FormKind {
    Task,
    Answer,
    Reopen,
    Register,
    AppendLog,
    TimelineFilter,
    TaskFilters,
    SaveCopy,
}

pub(super) struct Form {
    pub kind: FormKind,
    pub title: String,
    pub fields: Vec<Field>,
    pub focus: Focus,
    pub error: String,
    pub refusal: Option<Refusal>,
    pub show_code: bool,
    pub subtitle: Option<String>,
    pub submit_label: &'static str,
    mapping: ArgumentMapping,
    pub wrap_width: u16,
    base: Map<String, Value>,
    keyed: bool,
    request_key: RequestKey,
    pub task: Option<TaskForm>,
}
pub(super) struct Refusal {
    pub message: String,
    pub fix: String,
    pub code: Option<crate::error::ErrorCode>,
}

impl Refusal {
    pub fn from_error(error: &anyhow::Error) -> Self {
        if let Some(error) = error.downcast_ref::<super::service::ServiceError>() {
            Self {
                message: error.message.clone(),
                fix: error.fix.clone(),
                code: error.code,
            }
        } else if let Some(error) = crate::error::OriError::recognize(error) {
            Self {
                message: error.message,
                fix: error.fix,
                code: Some(error.code),
            }
        } else {
            Self {
                message: format!("{error:#}"),
                fix: String::new(),
                code: None,
            }
        }
    }

    pub fn text(&self, action: &str, show_code: bool) -> String {
        let mut text = format!("Ori did not {action}.\n{}", self.message);
        if !self.fix.is_empty() {
            text.push('\n');
            text.push_str("Fix: ");
            text.push_str(&self.fix);
        }
        if show_code && let Some(code) = self.code {
            let code = serde_json::to_value(code).expect("serialize error code");
            text.push('\n');
            text.push_str(code.as_str().expect("error code"));
        }
        text
    }
}

#[derive(Default)]
pub(super) struct RequestKey(Option<(Map<String, Value>, String)>);

impl RequestKey {
    pub fn apply(&mut self, args: &mut Map<String, Value>) -> Result<()> {
        if self.0.as_ref().is_none_or(|(old, _)| old != args) {
            let t = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
            self.0 = Some((args.clone(), format!("tui-{}-{t}", std::process::id())));
        }
        args.insert(
            "request_key".into(),
            json!(self.0.as_ref().expect("request key").1),
        );
        Ok(())
    }
}

impl Form {
    pub fn local(kind: FormKind, base: Map<String, Value>, fields: Vec<Field>) -> Self {
        Self {
            kind,
            title: String::new(),
            focus: if fields.is_empty() {
                Focus::Refusal
            } else {
                Focus::Field(0)
            },
            fields,
            error: String::new(),
            refusal: None,
            show_code: false,
            subtitle: None,
            submit_label: "save",
            mapping: ArgumentMapping::Fields,
            wrap_width: 0,
            base,
            keyed: false,
            request_key: RequestKey::default(),
            task: None,
        }
    }
    pub fn reopen(base: Map<String, Value>) -> Self {
        let mut form = Self::local(FormKind::Reopen, base, vec![]);
        form.title = format!(
            "Reopen {}?",
            form.base["task"].as_str().expect("decision id")
        );
        form.subtitle = Some("The recorded answer stays in the history.".into());
        form.submit_label = "reopen";
        form.keyed = true;
        form
    }
    pub fn decision_answer(base: Map<String, Value>, written: bool) -> Self {
        let mut fields = Vec::new();
        if written {
            fields.push(Field::text("answer", "Written answer", "", true).with_multiline());
        }
        fields.push(Field::text("reason", "Reason (optional)", "", false));
        let mut form = Self::local(FormKind::Answer, base, fields);
        form.title = format!(
            "Write answer for {}",
            form.base["task"].as_str().expect("decision id")
        );
        form.submit_label = "record answer";
        form.keyed = true;
        form
    }

    pub fn timeline_filter(
        filter: &Value,
        projects: Option<Vec<(String, String)>>,
        time: &LocalTime,
        now: Timestamp,
    ) -> Self {
        let selected = timeline_groups(filter);
        let mut fields = TIMELINE_GROUPS
            .iter()
            .map(|group| {
                let (key, label) = (group.key, group.label);
                let initial = if selected.contains(&key) {
                    TIMELINE_EVENT_ON
                } else {
                    TIMELINE_EVENT_OFF
                };
                Field::text(key, label, initial, false)
                    .choice([TIMELINE_EVENT_OFF, TIMELINE_EVENT_ON])
            })
            .collect::<Vec<_>>();
        let task = Field::text(
            "task",
            "Task ID",
            filter["task"].as_str().unwrap_or(""),
            false,
        );
        if projects.is_none() {
            fields.push(task);
        }
        let zone = time.label(now, 0);
        let period_field = |key: &str, label: &str| {
            let value = filter[key]
                .as_str()
                .map_or_else(String::new, |instant| time.period_input(instant));
            let mut field = Field::text(key, label, &value, false);
            field.hint = Some("YYYY-MM-DD or YYYY-MM-DD HH:MM".into());
            field
        };
        fields.extend([
            period_field("since", &format!("Period from ({zone})")),
            period_field("until", &format!("Period to ({zone}, exclusive)")),
        ]);
        if let Some(projects) = &projects {
            fields.push(
                Field::text("project", "Project", "", false).choice(
                    std::iter::once("").chain(projects.iter().map(|(path, _)| path.as_str())),
                ),
            );
        }
        let mut form = Self::local(FormKind::TimelineFilter, Map::new(), fields);
        form.mapping = ArgumentMapping::Timeline(projects.unwrap_or_default());
        form.title = "Filters".into();
        form.submit_label = "apply";
        form
    }

    pub fn append_log(mut base: Map<String, Value>) -> Self {
        base.insert("author".into(), json!({"kind":"owner"}));
        let mut form = Self::local(
            FormKind::AppendLog,
            base,
            vec![
                Field::text("text", "Text", "", true).with_multiline(),
                Field::text("artifact", "Pinned file (optional)", "", false),
            ],
        );
        form.title = "Append log entry".into();
        form.submit_label = "append log";
        form.keyed = true;
        form
    }

    pub fn register(directory: &str) -> Self {
        let mut directory = Field::text("project", "Directory", directory, true);
        directory.hint = Some("required".into());
        let mut key = Field::text("key", "Key", "", false);
        key.hint = Some("optional; letters for task IDs".into());
        let mut form = Self::local(FormKind::Register, Map::new(), vec![directory, key]);
        form.title = "Register project".into();

        form.submit_label = "register";
        form.mapping = ArgumentMapping::Register;
        form
    }

    pub fn enter_inserts_newline(&self) -> bool {
        self.multiline()
    }
    pub fn enter_submits(&self) -> bool {
        self.is_write(TaskWrite::Status)
    }
    pub fn enter_advances(&self) -> bool {
        !self.multiline()
            && !self.enter_submits()
            && !self.disclosure_focus()
            && !self.choosing_parent()
            && !self.on_last_field()
    }
    pub fn on_last_field(&self) -> bool {
        match self.focus {
            Focus::Field(i) => !(i + 1..self.fields.len()).any(|index| self.visible_field(index)),
            Focus::Refusal => true,
        }
    }
    fn focused_field(&self) -> Option<&Field> {
        match self.focus {
            Focus::Field(index) => Some(&self.fields[index]),
            Focus::Refusal => None,
        }
    }

    pub fn focused_kind(&self) -> Option<FieldKind> {
        self.focused_field().map(|field| field.kind)
    }

    pub fn newline(&mut self) {
        if let Focus::Field(index) = self.focus
            && self.fields[index].kind == FieldKind::Multiline
        {
            self.fields[index].input.insert("\n");
        }
    }

    pub fn text_input(&mut self) -> Option<&mut Editor> {
        let Focus::Field(index) = self.focus else {
            return None;
        };
        let field = &mut self.fields[index];
        matches!(field.kind, FieldKind::Text | FieldKind::Multiline).then_some(&mut field.input)
    }

    pub fn text_focus(&self) -> bool {
        self.focused_field()
            .is_some_and(|field| matches!(field.kind, FieldKind::Text | FieldKind::Multiline))
    }

    pub fn choice_focus(&self) -> bool {
        self.focused_field()
            .is_some_and(|field| field.kind == FieldKind::Choice)
    }

    fn has_error_code(&self) -> bool {
        self.refusal
            .as_ref()
            .is_some_and(|refusal| refusal.code.is_some())
    }

    pub fn can_toggle_code(&self) -> bool {
        self.has_error_code() && !self.text_focus()
    }

    pub fn multiline(&self) -> bool {
        self.focused_field().is_some_and(Field::multiline)
    }

    pub fn refuse(&mut self, error: &anyhow::Error) {
        self.error = format!("{error:#}");
        self.show_code = false;
        self.refusal = Some(Refusal::from_error(error));
        if !self.has_error_code() && self.focus == Focus::Refusal && !self.fields.is_empty() {
            self.focus = Focus::Field(self.fields.len() - 1);
        }
    }

    pub fn dirty(&self) -> bool {
        self.fields.iter().any(Field::changed)
    }
    pub fn cycle_choice(&mut self, direction: isize) {
        let Focus::Field(index) = self.focus else {
            unreachable!("choice focus")
        };
        let field = &mut self.fields[index];
        assert!(field.kind == FieldKind::Choice);
        let selected = field.choices.iter().position(|s| *s == field.input.value);
        let next = selected.map_or(0, |i| {
            (i as isize + direction).rem_euclid(field.choices.len() as isize) as usize
        });
        field.input = Editor::from(&field.choices[next]);
        if selected != Some(next) {
            if self.kind == FormKind::TimelineFilter && field.key == "project" {
                let scoped = !field.input.value.is_empty();
                self.fields.truncate(index + 1);
                if scoped {
                    self.fields.push(Field::text("task", "Task ID", "", false));
                }
            } else {
                self.task_choice_changed(index);
            }
        }
    }
    pub(super) fn keep_guard(&mut self, record: &Value) {
        if self.incoming_link() {
            let task = self.task.as_mut().expect("link form");
            let source = task
                .candidates
                .iter_mut()
                .find(|row| row["id"] == record["id"])
                .expect("loaded source");
            *source = record.clone();
            return;
        }
        self.base
            .insert("if_revision".into(), record["revision"].clone());
    }

    pub fn reload_scope(&self) -> Value {
        if self.incoming_link() {
            let Some(source) = self.link_source() else {
                return Value::Null;
            };
            return json!({"project":source["project"],"task":source["id"],"if_revision":source["revision"]});
        }
        Value::Object(self.base.clone())
    }
    pub fn keep_edits(&mut self, previous: &Self) {
        for field in &mut self.fields {
            if let Some(old) = previous.fields.iter().find(|old| old.key == field.key)
                && old.changed()
            {
                field.input = old.input.clone();
            }
        }
        if let Some(old) = previous.focused_field()
            && let Some(index) = self.fields.iter().position(|field| field.key == old.key)
            && self.visible_field(index)
        {
            self.focus = Focus::Field(index);
        }
    }

    pub fn event_focus(&self) -> bool {
        self.kind == FormKind::TimelineFilter
            && matches!(self.focus, Focus::Field(i) if i < TIMELINE_GROUPS.len())
    }

    pub fn move_event_focus(&mut self, key: KeyCode) -> bool {
        if !self.event_focus() {
            return false;
        }
        let Focus::Field(index) = self.focus else {
            unreachable!("event checkbox")
        };
        let next = match key {
            KeyCode::Up => index.saturating_sub(2).max(index % 2),
            KeyCode::Down => index + 2,
            KeyCode::Left if index % 2 == 1 => index - 1,
            KeyCode::Right if index % 2 == 0 => index + 1,
            KeyCode::Left | KeyCode::Right => index,
            _ => return false,
        };
        if next < TIMELINE_GROUPS.len() {
            self.focus = Focus::Field(next);
        }
        true
    }

    pub fn step(&mut self, delta: isize) {
        let mut stops: Vec<_> = (0..self.fields.len())
            .filter(|&index| self.visible_field(index))
            .map(Focus::Field)
            .collect();
        if self.has_error_code() && self.has_refusal_focus_stop() {
            stops.push(Focus::Refusal);
        }
        if !stops.is_empty() {
            let index = stops
                .iter()
                .position(|&focus| focus == self.focus)
                .unwrap_or(0);
            let next = (index as isize + delta).rem_euclid(stops.len() as isize);
            self.focus = stops[next as usize];
        }
    }

    fn register_arguments(&self) -> Result<Map<String, Value>> {
        let [directory, key] = self.fields.as_slice() else {
            unreachable!("register fields")
        };
        let directory = &directory.input.value;
        ensure!(!directory.trim().is_empty(), "Directory is required");
        let directory = std::path::Path::new(directory);
        let absolute = if directory.is_absolute() {
            directory.to_path_buf()
        } else {
            std::env::current_dir()?.join(directory)
        };
        let mut args = Map::from_iter([(
            "project".into(),
            json!(absolute.to_str().context("Directory must be UTF-8")?),
        )]);
        if !key.input.value.is_empty() {
            args.insert("key".into(), json!(key.input.value));
        }
        Ok(args)
    }

    fn timeline_arguments(&self) -> Map<String, Value> {
        let mut args = self.base.clone();
        let (groups, filters) = self.fields.split_at(TIMELINE_GROUPS.len());
        let selected = groups
            .iter()
            .filter(|field| field.input.value == TIMELINE_EVENT_ON)
            .map(|field| field.key.as_str())
            .collect::<Vec<_>>();
        set_groups(&mut args, &selected);
        args.extend(
            filters
                .iter()
                .filter(|field| !field.input.value.is_empty())
                .map(|field| (field.key.clone(), json!(field.input.value))),
        );
        args
    }

    pub fn arguments(&mut self) -> Result<Map<String, Value>> {
        match self.mapping {
            ArgumentMapping::Register => self.register_arguments(),
            ArgumentMapping::Timeline(_) => Ok(self.timeline_arguments()),
            _ => self.operation_arguments(),
        }
    }

    fn operation_arguments(&mut self) -> Result<Map<String, Value>> {
        let mut args = self.base.clone();
        let update = matches!(self.mapping, ArgumentMapping::Update);
        for (index, field) in self.fields.iter().enumerate() {
            if field.kind == FieldKind::Disclosure || !self.include_task_field(index) {
                continue;
            }
            let text = &field.input.value;
            ensure!(
                !field.required || !text.trim().is_empty(),
                "{} is required",
                field.label
            );
            if update && !field.changed() {
                continue;
            }
            let value = if update {
                Self::edit_field_argument(field)?
            } else if text.is_empty() {
                continue;
            } else {
                json!(text)
            };
            args.insert(field.key.clone(), value);
        }
        self.map_task_arguments(&mut args)?;
        if self.keyed {
            self.request_key.apply(&mut args)?;
        }
        Ok(args)
    }
}
