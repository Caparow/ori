use super::app::{App, InspectorAction, Layer, Mode, ProjectSegment, TaskTab, View};
use super::command::hints::chord;
pub(super) use super::command::hints::{HINTS, HintId};
use super::command::{self, Command, Navigation, SECTIONS};
#[cfg(test)]
pub(super) use super::command::{SECTION_FILES, SECTION_FLOWS, SECTION_TASKS};
use crate::tui::form::{FieldKind, FormKind, TaskWrite};
use crossterm::event::KeyCode::{self, BackTab, Char, Enter, Esc, Left, PageDown, PageUp, Right};

use crossterm::event::{KeyEvent, KeyModifiers};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum TaskAction {
    Edit,
    Add,
    Link,
    Unlink,
    Move,
    Archive,
    Restore,
    Status,
    Note,
    Log,
    Answer,
    Reopen,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Action {
    Run(Command),
    Open,
    Escape,
    Move(isize),
    Tab(isize),
    Segment(isize),
    Arrow(bool),
    Projects,
    Actions,
    Menu(TaskAction),
    RemoveLink,
    ClearFilter,
    ResetSearch,
    ToggleChoice,
    Details,
    ToggleDetails,
    Submit,
    Input,
    Newline,
    SaveMine,
    UseSaved,
    Reload,
}

#[derive(Clone, Copy)]
struct LabelOverride {
    full: &'static str,
    short: &'static str,
}

#[derive(Clone, Copy)]
enum BindingName {
    Hint {
        id: HintId,
        label_override: Option<LabelOverride>,
    },
    Named {
        chord: &'static str,
        label: &'static str,
    },
}

#[derive(Clone, Copy)]
pub(super) struct Binding {
    name: BindingName,
    pub key: KeyCode,
    pub modifiers: KeyModifiers,
    pub action: Action,
}

use Action::*;

macro_rules! bind {
    ($key:tt, $label:expr, $action:expr $(,)?) => {{
        let (key, modifiers, chord) = chord!($key);
        Binding {
            name: BindingName::Named {
                chord,
                label: $label,
            },
            key,
            modifiers,
            action: $action,
        }
    }};
}

const fn hinted(id: HintId, action: Action) -> Binding {
    let hint = &HINTS[id as usize];
    Binding {
        name: BindingName::Hint {
            id,
            label_override: None,
        },
        key: hint.code,
        modifiers: hint.modifiers,
        action,
    }
}

impl Binding {
    const fn menu(self, label: &'static str, action: TaskAction) -> Self {
        let name = match self.name {
            BindingName::Named { chord, .. } => BindingName::Named { chord, label },
            BindingName::Hint { .. } => self.with_label(label, label).name,
        };
        Self {
            name,
            action: Menu(action),
            ..self
        }
    }

    pub(super) const fn with_label(self, full: &'static str, short: &'static str) -> Self {
        let BindingName::Hint { id, .. } = self.name else {
            panic!("only a hint can override its label")
        };
        Self {
            name: BindingName::Hint {
                id,
                label_override: Some(LabelOverride { full, short }),
            },
            ..self
        }
    }

    pub(super) fn hint(self) -> Option<HintId> {
        match self.name {
            BindingName::Hint { id, .. } => Some(id),
            BindingName::Named { .. } => None,
        }
    }

    pub(super) fn caption(self) -> String {
        format!("{} {}", self.chord(), self.label())
    }

    pub(super) fn command(self) -> Command {
        let Run(command) = self.action else {
            unreachable!("command binding")
        };
        command
    }

    pub(super) fn chord(self) -> &'static str {
        match self.name {
            BindingName::Hint { id, .. } => id.chord(),
            BindingName::Named { chord, .. } => chord,
        }
    }

    pub(super) fn label(self) -> &'static str {
        match self.name {
            BindingName::Hint { id, label_override } => {
                label_override.map_or(id.spec().label, |label| label.full)
            }
            BindingName::Named { label, .. } => label,
        }
    }
}

macro_rules! binding_tables {
    ($( $heading:literal => { $( $vis:vis $name:ident: $kind:ident = $value:expr; )* } ),+ $(,)?) => {
        $( $( $vis const $name: binding_tables!(@type $kind) = $value; )* )*
        #[cfg(test)]
        pub(super) const BINDING_TABLES: &[&[Binding]] = &[
            $( $(binding_tables!(@slice $kind $name),)* )*
        ];
    };
    (@type key) => { Binding };
    (@type table) => { &'static [Binding] };
    (@slice key $name:ident) => { std::slice::from_ref(&$name) };
    (@slice table $name:ident) => { $name };
}

binding_tables! {
    "Views" => {
        PROJECT_PICKER: key = bind!('P', "project picker", Projects);
        BROWSE: table = &[
            bind!('1', SECTIONS[0].0, Run(SECTIONS[0].2)),
            bind!('2', SECTIONS[1].0, Run(SECTIONS[1].2)),
            NAV_TIMELINE,
            NAV_ALL_TASKS,
            bind!('5', SECTIONS[4].0, Run(SECTIONS[4].2)),
            bind!('6', SECTIONS[5].0, Run(SECTIONS[5].2)),
            PROJECTS,
            PROJECT_PICKER,
            NEW_TASK,
            QUIT,
            MORE,
        ];
        PROJECTS: key = hinted(HintId::Projects, Run(Command::Navigate(Navigation::Projects(ProjectSegment::Registered))));
        pub(super) REGISTER: key = hinted(HintId::Register, Run(Command::Navigate(Navigation::Register)));
        REGISTER_HERE: key = hinted(HintId::RegisterHere, REGISTER.action);
        COMMANDS: key = hinted(HintId::Commands, Run(Command::Commands));
        CONTROL_K: key = bind!((Ctrl 'K'), "commands", Run(Command::Commands));
        SEARCH: key = hinted(HintId::Search, Run(Command::Search));
        pub(super) RETRY: key = hinted(HintId::Retry, Run(Command::Refresh));
        pub(super) BACK: key = hinted(HintId::BackEsc, Run(Command::Navigate(Navigation::Back)));
        KEYS: key = hinted(HintId::Keys, Run(Command::Help));
        QUIT: key = hinted(HintId::Quit, Run(Command::Quit));
        MORE: key = hinted(HintId::More, Run(Command::More));
        pub(super) INTERRUPT: key = bind!((Ctrl 'C'), "exit", Run(Command::Quit));
        BROWSE_NAVIGATION: table = &[
            RETRY, NEXT_TAB, PREVIOUS_TAB, BACK,
            bind!(Backspace, "back", BACK.action),
        ];
        NAV_TIMELINE: key = hinted(HintId::Timeline, Run(SECTIONS[2].2));
        NAV_ALL_TASKS: key = hinted(HintId::AllTasks, Run(SECTIONS[3].2));
        PICKER: table = &[
            OPEN,
            MOVE,
            REGISTER,
            CLOSE,
        ];
        HELP: table = &[CLOSE, MOVE.with_label("scroll", "scroll")];
        UNAVAILABLE: table = &[
            MOVE,
            hinted(HintId::LeaveEsc, Escape).with_label("back", "back"),
        ];
    },
    "Lists" => {
        UNAVAILABLE_BACK: key = bind!(Backspace, "back", Escape);
        RESULT_UP: key = bind!((Vertical Up), "results", Move(-1));
        COMMAND_UP: key = bind!(Up, "previous", Move(-1));
        pub(super) OPEN: key = hinted(HintId::Open, Open);
        MOVE: key = hinted(HintId::Move, Move(1));
        pub(super) SCROLL_DETAILS: key = MOVE.with_label("scroll details", "scroll");
        MOVEMENT: table = &[
            MOVE,
            bind!('g', "first row", Move(isize::MIN)),
            bind!('G', "last row", Move(isize::MAX)),
            bind!(Up, "move up", Move(-1)),
            bind!('j', "move down", Move(1)),
            bind!('k', "move up", Move(-1)),
            bind!(PageDown, "next page", Move(10)),
            bind!(PageUp, "previous page", Move(-10)),
            bind!(Home, "first row", Move(isize::MIN)),
            bind!(End, "last row", Move(isize::MAX)),
        ];
        SEGMENT: key = hinted(HintId::Segment, Action::Segment(1));
        PREV_SEGMENT: key = bind!('V', "previous segment", Action::Segment(-1));
        pub(super) NEXT_PROJECT: key = bind!(Tab, "project", NEXT_TAB.action);
        PREVIOUS_PROJECT: key = bind!(BackTab, "previous project", PREVIOUS_TAB.action);
        NEXT_TAB: key = hinted(HintId::NextTab, Action::Tab(1));
        PREVIOUS_TAB: key = bind!(BackTab, "previous tab", Action::Tab(-1));
        LEFT: key = hinted(HintId::Parent, Arrow(false));
        FOLD: key = hinted(HintId::Fold, Arrow(true));
        pub(super) LOGS: key = hinted(HintId::Logs, Run(Command::ToggleLogs));
        pub(super) REOPEN: key = hinted(HintId::Reopen, Run(Command::Reopen));
        pub(super) FILTER_EVENTS: key = hinted(HintId::Filter, Run(Command::Navigate(Navigation::FilterTimeline)));
        CLEAR_ONE: key = hinted(HintId::ClearOne, ClearFilter);
        pub(super) CLEAR: key = hinted(HintId::Clear, ClearFilter);
        TOGGLE_DETAILS: key = hinted(HintId::Details, ToggleDetails);
        pub(super) DETAILS: key = hinted(HintId::Info, Details);
        TOGGLE: key = hinted(HintId::Toggle, Arrow(true));
        CHOOSE: key = hinted(HintId::EnterFilter, ToggleChoice);
        TASK_FILTER: key = hinted(HintId::Filter, Run(Command::Navigate(Navigation::TaskFilters)));
        SEARCH_INPUT: table = &[
            FORM_ENTER,
            MOVE.with_label("results", "results"),
            hinted(HintId::Filters, Action::Tab(1)),
            hinted(HintId::Reset, ResetSearch),
            FORM_CHANGE,
            CLOSE,
        ];
        pub(super) CLOSE: key = hinted(HintId::LeaveEsc, Escape).with_label("close", "close");
    },
    "Tasks" => {
        MENU_ANSWER: key = WRITE_ANSWER.menu("Write an answer", TaskAction::Answer);
        MENU_REOPEN: key = REOPEN.menu("Reopen decision", TaskAction::Reopen);
        WORK: table = &[
            NEXT_TAB,
            STATUS,
            WORK_ACTIONS,
            ADD_NOTE,
            EDIT_TASK,
            CLOSE,
            DETAILS,
        ];
        pub(super) WORK_ACTIONS: key = hinted(HintId::Actions, Actions);
        ADD_NOTE: key = hinted(HintId::Note, Run(Command::Note));
        EDIT_TASK: key = hinted(HintId::Edit, Menu(TaskAction::Edit));
        ARCHIVE_TASK: key = bind!('x', "archive", Menu(TaskAction::Archive));
        RESTORE_TASK: key = hinted(HintId::Restore, Menu(TaskAction::Restore));
        ADD_SUBTASK: key = bind!('n', "add a subtask", Menu(TaskAction::Add));
        LINK_TASK: key = bind!('l', "link", Menu(TaskAction::Link));
        UNLINK_TASK: key = bind!('u', "remove link", Menu(TaskAction::Unlink));
        MOVE_TASK: key = bind!('m', "move", Menu(TaskAction::Move));
        WORK_DIRECT: table = &[
            ADD_SUBTASK,
            LINK_TASK,
            UNLINK_TASK,
            ARCHIVE_TASK,
            RESTORE_TASK,
            MOVE_TASK,
        ];
        APPEND_LOG: key = hinted(HintId::Log, Run(Command::AppendLog));
        MENU: table = &[
            OPEN.with_label("choose", "choose"),
            MOVE,
            CLOSE,
        ];
        MENU_DISABLED: table = &[MOVE, CLOSE];
        MENU_TASKS: table = &[
            ADD_SUBTASK.menu("Add a subtask", TaskAction::Add),
            LINK_TASK.menu("Link to another task", TaskAction::Link),
            UNLINK_TASK.menu("Remove a link…", TaskAction::Unlink),
            MOVE_TASK.menu("Move to another parent or project", TaskAction::Move),
            ARCHIVE_TASK.menu("Archive branch", TaskAction::Archive),
            RESTORE_TASK.menu("Restore branch", TaskAction::Restore),
        ];
        ROW_MENU: table = &[
            ROW_MENU_EDIT,
            STATUS.menu("Change status", TaskAction::Status),
            ADD_NOTE.menu("Add note", TaskAction::Note),
            APPEND_LOG.menu("Append root log", TaskAction::Log),
        ];
        ROW_MENU_EDIT: key = EDIT_TASK.menu("Edit fields", TaskAction::Edit);
        STATUS: key = hinted(HintId::Status, Run(Command::Status));
        LINKS: key = hinted(HintId::Unlink, RemoveLink);
        NEW_TASK: key = hinted(HintId::New, Run(Command::Navigate(Navigation::NewProjectTask)));
        pub(super) SAVE_COPY: key = SAVE_FILE.with_label("save a copy", "save");
        SAVE_FILE: key = hinted(HintId::SaveCopy, Run(Command::SaveCopy));
        OWNER: key = hinted(HintId::Owner, Run(Command::Owner));
        TASK_NAVIGATION: table = &[OPEN, PREVIOUS_TAB, DETAILS, RETRY];
        DECISION: table = &[
            OPEN.with_label("choose", "choose"),
            MOVE,
            WRITE_ANSWER,
            WHOLE_CONTEXT,
            DECISION_HISTORY,
            DECISION_BACK,
        ];
        pub(super) DIFFERENT_ANSWER: key = WRITE_ANSWER.with_label("Write a different answer", "write");
        pub(super) WRITE_ANSWER: key = hinted(HintId::Answer, Run(Command::Answer));
        pub(super) WHOLE_CONTEXT: key = hinted(HintId::Context, Run(Command::Context));
        DECISION_HISTORY: key = hinted(HintId::History, Run(Command::Navigate(Navigation::History)));
        DECISION_BACK: key = hinted(HintId::BackEsc, Escape);
        FORM: table = &[FORM_SAVE, FORM_NEXT_FIELD, FORM_CHANGE, FORM_CANCEL];
        FORM_SAVE: key = hinted(HintId::Submit, Submit);
        FORM_NEXT_FIELD: key = hinted(HintId::NextField, Action::Tab(1));
        FORM_CHANGE: key = hinted(HintId::Change, Arrow(true));
        FORM_CANCEL: key = hinted(HintId::LeaveEsc, Escape);
        FORM_NAVIGATION: table = &[
            FORM_NEXT_FIELD, PREVIOUS_TAB, RELOAD,];
        FORM_FIELD_ARROWS: table = &[
            bind!(Down, "next field", Action::Tab(1)),
            bind!(Up, "previous field", Action::Tab(-1)),
        ];
        pub(super) RELOAD: key = hinted(HintId::Reload, Reload);
        pub(super) SAVE_MINE: key = hinted(HintId::SaveMine, SaveMine);
        pub(super) USE_SAVED: key = hinted(HintId::UseSaved, UseSaved);
        EDIT_CONFLICT: table = &[
            SAVE_MINE,
            USE_SAVED,
            FORM_CANCEL,
        ];
        STATUS_FORM: table = &[
            hinted(HintId::Enter, Submit).with_label("change status", "change status"),
            FORM_CHANGE.with_label("status", "status"),
            FORM_NEXT_FIELD, FORM_CANCEL,
        ];
        STATUS_RETRY: key = hinted(HintId::Enter, Submit).with_label("retry", "retry");
        MOVE_RESULT: table = &[
            OPEN,
            hinted(HintId::LeaveEsc, Escape).with_label("done", "done"),
        ];
        NEWLINE: key = hinted(HintId::Newline, Newline);
        FILTER_GRID: key = hinted(HintId::Grid, FORM_CHANGE.action);
        FILTER_TOGGLE: key = hinted(HintId::Toggle, ToggleChoice);
        PARENT_UP: key = bind!(Up, "previous parent", Move(-1));
        PARENT_DOWN: key = bind!(Down, "next parent", Move(1));
        FORM_ENTER: key = hinted(HintId::Enter, Open);
        FORM_MULTILINE: table = &[
            bind!((Alt Enter), "new line", Newline),
            bind!((Shift Enter), "new line", Newline),
        ];
        REVIEW: table = &[
            WRITTEN_SUBMIT,
            hinted(HintId::LeaveEsc, Escape).with_label("back to options", "back"),
        ];
        WRITTEN: table = &[
            WRITTEN_SUBMIT,
            NEWLINE,
            FORM_NEXT_FIELD,
            DECISION_BACK,
        ];
        WRITTEN_SUBMIT: key = hinted(HintId::Submit, Submit).with_label("record answer", "record");
        DISCARD: table = &[
            FORM_ENTER.with_label("discard", "discard"),
            hinted(HintId::LeaveEsc, Escape).with_label("keep editing", "keep"),
        ];
        CONFIRM_LINK: table = &[
            FORM_ENTER.with_label("remove link", "remove link"),
            hinted(HintId::LeaveEsc, Escape).with_label("keep", "keep"),
        ];
    },
}

pub(super) fn interrupts(key: KeyEvent) -> bool {
    INTERRUPT.matches(key)
}

pub(super) fn action_items(app: &App) -> Vec<(Binding, Option<&'static str>)> {
    let Some(target) = app.target() else {
        return Vec::new();
    };
    if target.archived() {
        return MENU_TASKS
            .iter()
            .filter(|binding| binding.action == Menu(TaskAction::Restore) && target.root())
            .map(|&binding| (binding, None))
            .collect();
    }
    if target.decision() {
        let mut actions = vec![(ROW_MENU_EDIT, None)];
        if target.record["resolution"] == "answered" {
            actions.push((MENU_REOPEN, None));
        } else if target.record["status"] != "closed" {
            actions.push((MENU_ANSWER, None));
        }
        return actions;
    }
    ROW_MENU
        .iter()
        .chain(MENU_TASKS.iter())
        .copied()
        .filter_map(|binding| {
            let Menu(key) = binding.action else {
                return None;
            };
            if key == TaskAction::Restore || (key == TaskAction::Log && !target.root()) {
                return None;
            }
            if key == TaskAction::Unlink
                && target.record["counts"]["links"].as_u64() == Some(0)
                && !app.inspector.as_ref().is_some_and(|task| {
                    task.actions()
                        .any(|a| matches!(a, InspectorAction::Link(_)))
                })
            {
                return None;
            }
            let disabled = if key == TaskAction::Archive && !target.root() {
                Some("Only top-level tasks can be archived")
            } else {
                None
            };
            Some((binding, disabled))
        })
        .collect()
}

fn selected_link(app: &App) -> bool {
    app.inspector.as_ref().is_some_and(|task| {
        task.file.is_none()
            && task.event_detail.is_none()
            && task.record["historical"] != true
            && task.record["archived"] != true
            && matches!(task.selected_action(), Some(InspectorAction::Link(_)))
    })
}

fn work_bindings(app: &App) -> impl Iterator<Item = Binding> {
    let task = app.inspector.as_ref().expect("task layer");
    WORK.iter().copied().filter(|binding| {
        if binding.action == Actions {
            return !action_items(app).is_empty();
        }
        task.record["archived"] != true
            || !matches!(
                binding.action,
                Menu(TaskAction::Edit) | Run(Command::Status | Command::Note)
            )
    })
}

pub(super) fn list_tabs(app: &App) -> [Binding; 2] {
    if app.inspector.is_some() {
        [NEXT_TAB, PREVIOUS_TAB]
    } else {
        [NEXT_PROJECT, PREVIOUS_PROJECT]
    }
}

pub(super) const DISCOVERY: [Binding; 2] = [SEARCH, COMMANDS];

pub(super) fn clear_hint() -> Binding {
    let clear = HintId::Clear.spec().short_label;
    CLEAR.with_label(clear, clear)
}

pub(super) fn chrome_active(app: &App) -> bool {
    matches!(
        app.top_layer(),
        Layer::Browse | Layer::Task | Layer::Decision | Layer::Detail
    )
}

pub(super) fn section_key(index: usize) -> &'static str {
    BROWSE[index].chord()
}

pub(super) fn segment_cue() -> String {
    format!("{}/{}", SEGMENT.chord(), PREV_SEGMENT.chord())
}

#[cfg(test)]
pub(super) use super::app::sections;

impl App {
    pub(super) fn arrow_labels(&self) -> ((Binding, bool), (Binding, bool)) {
        (
            (LEFT, self.arrow_bound(false)),
            (FOLD, self.arrow_bound(true)),
        )
    }
}

fn fold_hint(app: &App) -> Option<Binding> {
    if app.arrow_bound(true) {
        Some(FOLD)
    } else if app.arrow_bound(false) {
        Some(LEFT)
    } else {
        None
    }
}

fn local(app: &App, decision_context_hint: bool) -> Vec<Binding> {
    let has_decision_context = app.decision_expanded || decision_context_hint;
    match app.top_layer() {
        Layer::Keys => return HELP.to_vec(),
        Layer::Discard => return DISCARD.to_vec(),
        Layer::RemoveLink => return CONFIRM_LINK.to_vec(),
        Layer::Review => {
            let mut entries = REVIEW.to_vec();
            if app.deferred.is_some() {
                entries.insert(1, RELOAD);
            }
            return entries;
        }
        Layer::Actions => {
            if app.link_choices().is_none()
                && action_items(app)
                    .get(app.action_selection())
                    .is_some_and(|(_, disabled)| disabled.is_some())
            {
                return MENU_DISABLED.to_vec();
            }
            return MENU.to_vec();
        }
        Layer::Projects => return PICKER.to_vec(),
        Layer::Unavailable => return UNAVAILABLE.to_vec(),
        Layer::Form => {
            let Mode::Form(form) = &app.mode else {
                unreachable!("form layer")
            };
            if form.kind == FormKind::Answer {
                match form.focused_kind() {
                    Some(FieldKind::Multiline) => return WRITTEN.to_vec(),
                    Some(FieldKind::Text) => {
                        return vec![WRITTEN_SUBMIT, FORM_NEXT_FIELD, DECISION_BACK];
                    }
                    _ => {}
                }
            }
            if form.conflict().is_some() {
                return EDIT_CONFLICT.to_vec();
            }
            let mut bindings = if form.kind == FormKind::Reopen {
                vec![FORM_SAVE.with_label("reopen", "reopen"), FORM_CANCEL]
            } else if form.kind == FormKind::Answer {
                vec![WRITTEN_SUBMIT, FORM_NEXT_FIELD, DECISION_BACK]
            } else if form.is_write(TaskWrite::Status) {
                if form.error.is_empty() {
                    STATUS_FORM.to_vec()
                } else {
                    vec![STATUS_RETRY, FORM_CANCEL]
                }
            } else if form.blocked() {
                vec![FORM_CANCEL]
            } else {
                let mut entries = FORM.to_vec();
                let short = if form.kind == FormKind::TaskFilters {
                    "apply"
                } else {
                    form.submit_label
                };
                entries[0] = FORM_SAVE.with_label(form.submit_label, short);
                if form.event_focus() {
                    entries[2] = TOGGLE;
                    entries.insert(2, FILTER_GRID);
                }
                if form.fields.len() == 1 {
                    entries.remove(1);
                }
                entries
            };
            if !form.choice_focus() {
                bindings.retain(|binding| !matches!(binding.action, Arrow(_)));
            }
            if form.enter_inserts_newline() && !form.blocked() {
                bindings.push(NEWLINE);
            }
            if form.can_toggle_code() {
                bindings.push(DETAILS);
            }
            return bindings;
        }
        Layer::Commands => return vec![OPEN.with_label("run", "run"), MOVE, CLOSE],
        Layer::MoveResult => return MOVE_RESULT.to_vec(),
        Layer::Search => {
            let search = app.search.as_ref().expect("search layer");
            let mut entries: Vec<Binding> = SEARCH_INPUT
                .iter()
                .copied()
                .filter(|entry| match entry.action {
                    Open | Move(_) => search.results.len() > 0 || search.page().more(),
                    Arrow(_) => search.can_change_setting(),
                    _ => true,
                })
                .collect();
            if search.can_filter() {
                let after_tab = entries
                    .iter()
                    .position(|entry| entry.hint() == Some(HintId::Filters))
                    .map_or(entries.len(), |index| index + 1);
                if search.inside_filter {
                    entries.retain(|entry| entry.hint() != Some(HintId::Change));
                    entries.splice(
                        after_tab..after_tab,
                        [
                            FILTER_TOGGLE,
                            FORM_CHANGE.with_label("value", "value"),
                            CLEAR_ONE,
                        ],
                    );

                    if let Some(close) = entries.iter_mut().find(|entry| entry.action == Escape) {
                        *close = close.with_label("leave filter", "leave");
                    }
                } else {
                    entries.insert(after_tab, CHOOSE);
                }
            }
            return entries;
        }
        _ => {}
    }
    if app.top_layer() == Layer::Task {
        if selected_link(app) {
            return [LINKS, OPEN]
                .into_iter()
                .chain(
                    work_bindings(app).filter(|b| ![LINKS.action, OPEN.action].contains(&b.action)),
                )
                .collect();
        }
        let task = app.inspector.as_ref().expect("task layer");
        if let Some(file) = &task.file {
            return file_hints(&file.row);
        }
        if task.event_detail.is_some() {
            return vec![DECISION_BACK];
        }
        return match task.tab {
            TaskTab::Work => std::iter::once(MOVE)
                .filter(|_| task.actions().next().is_some())
                .chain(work_bindings(app))
                .collect(),
            TaskTab::Files => {
                let mut entries = Vec::new();
                if let Some(row) = app.selected_file() {
                    entries.push(OPEN);
                    if row["source"] == "stored" {
                        entries.push(SAVE_FILE);
                    }
                }
                entries.extend([NEXT_TAB, CLOSE]);
                entries
            }
            TaskTab::Log => {
                let mut entries = Vec::new();
                if task.can_append_log() {
                    entries.push(APPEND_LOG);
                }
                entries.extend([NEXT_TAB, CLOSE]);
                if matches!(task.selected_action(), Some(InspectorAction::History(_))) {
                    entries.push(DETAILS);
                }
                entries
            }
            TaskTab::Flow => {
                let other = task.budget_root().map_or(PREVIOUS_TAB, |_| OWNER);
                vec![MOVE, NEXT_TAB, other, DETAILS, CLOSE]
            }
            TaskTab::Timeline => vec![OPEN, NEXT_TAB, DETAILS, CLOSE],
            TaskTab::Decisions => vec![OPEN, NEXT_TAB, CLOSE],
        };
    }
    match app.loc.view {
        View::Workspace | View::AllTasks(_) | View::AllFlows(_) | View::Projects(_)
            if app.no_projects() =>
        {
            vec![REGISTER_HERE, QUIT]
        }
        View::Workspace if app.rows.is_empty() => vec![NAV_ALL_TASKS, NAV_TIMELINE, SEARCH],
        View::Workspace => vec![OPEN, MOVE, PROJECTS, SEARCH],
        View::File => file_hints(&app.loc.owner),
        View::Inbox(_) => {
            let [next, previous] = list_tabs(app);
            vec![OPEN, next, SEGMENT, PREV_SEGMENT, previous]
        }
        View::Timeline => {
            let mut bindings = if app.rows.is_empty() && !app.has_load_more_row() {
                vec![LOGS, FILTER_EVENTS]
            } else {
                vec![OPEN, DETAILS, LOGS, FILTER_EVENTS, MOVE]
            };
            if app.filters_active() {
                bindings.push(CLEAR);
            }
            if app.project_tab().is_some() {
                bindings.insert(usize::from(!app.rows.is_empty()), list_tabs(app)[0]);
            }
            bindings
        }
        View::Tree(_) => {
            if app.empty_project() {
                vec![NEW_TASK, PROJECTS]
            } else {
                let mut bindings = Vec::new();
                if !app.rows.is_empty() {
                    bindings.push(OPEN);
                    bindings.extend(fold_hint(app));
                    let row = app.selected();
                    if super::app::owner_id(&row).is_string()
                        && row["archived"] != true
                        && row["type"] != "decision"
                    {
                        bindings.push(STATUS);
                    }
                }
                if app.target().is_some_and(|t| !t.archived()) && !action_items(app).is_empty() {
                    bindings.push(WORK_ACTIONS);
                }
                bindings.extend([
                    TASK_FILTER,
                    NEW_TASK,
                    list_tabs(app)[0],
                    SEGMENT,
                    PREV_SEGMENT,
                ]);
                if app.filters_active() {
                    bindings.push(CLEAR);
                }
                bindings
            }
        }
        View::AllTasks(_) => {
            let mut bindings = vec![OPEN];
            bindings.extend(fold_hint(app));
            bindings.push(TASK_FILTER);
            if app.filters_active() {
                bindings.push(CLEAR);
            }
            bindings.push(SEGMENT);
            bindings
        }
        View::AllFlows(_) => {
            let mut hints = vec![OPEN, SEGMENT, MOVE];
            if app.selected()["budget_root"].is_string() {
                hints.push(OWNER);
            }
            hints
        }
        View::ProjectFiles => {
            let mut hints = vec![OPEN, list_tabs(app)[0]];
            if app
                .selected_file()
                .is_some_and(|row| row["source"] == "stored")
            {
                hints.push(SAVE_FILE);
            }
            hints
        }
        View::Projects(_) => {
            vec![OPEN, REGISTER, SEGMENT]
        }
        View::Decision if app.loc.owner["resolution"] == "answered" => {
            let mut hints = Vec::new();
            if app.loc.owner["historical"] != true
                && app.loc.owner["archived"] != true
                && app.loc.owner["ancestor_historical"] != true
            {
                hints.push(REOPEN);
            }
            if has_decision_context {
                hints.push(WHOLE_CONTEXT);
            }
            hints.push(DECISION_HISTORY);
            if app.loc.owner["parent"].is_string() {
                hints.push(OWNER);
            }
            hints.push(DECISION_BACK);
            hints
        }
        View::Decision => DECISION
            .iter()
            .copied()
            .filter(|binding| match binding.action {
                Open | Move(_) => !app.rows.is_empty() && !app.decision_expanded,
                Run(Command::Answer) => app.can_answer_decision() && !app.decision_expanded,
                Run(Command::Context) => has_decision_context,
                _ => true,
            })
            .collect(),
        View::History => {
            let mut hints = Vec::new();
            if !app.rows.is_empty() || app.has_load_more_row() {
                hints.push(OPEN);
                if !app.load_more_selected() {
                    hints.push(DETAILS);
                }
            }
            if app.rows.len() > 1 || app.has_load_more_row() {
                hints.push(MOVE);
            }
            hints.push(DECISION_BACK);
            hints
        }
        View::HistoryEvent => {
            vec![CLOSE]
        }
        _ => vec![OPEN, MOVE, CLOSE],
    }
}

fn file_hints(row: &serde_json::Value) -> Vec<Binding> {
    let mut entries = Vec::new();
    if row["source"] == "stored" {
        entries.push(SAVE_FILE);
    }
    if row["task_id"].is_string() {
        entries.push(OWNER);
    }
    entries.push(DECISION_BACK);
    entries
}

pub(super) fn text_focus(app: &App) -> bool {
    match app.top_layer() {
        Layer::Review => true,
        Layer::Form => {
            matches!(&app.mode, Mode::Form(form) if form.conflict().is_none() && form.text_focus())
        }
        Layer::Search => {
            app.search.as_ref().expect("search layer").focus == super::app::search::Focus::Query
        }
        Layer::Commands => true,
        _ => false,
    }
}

pub(super) fn can_retry(app: &App) -> bool {
    !text_focus(app) && app.retry_target().is_some()
}

#[derive(Clone, Copy)]
pub(super) enum Place {
    Keyboard,
    Discovery,
    Footer { discovery: bool, details: bool },
    TimelineFilter,
    Retry,
    FilePreview,
    WorkPreview,
    AnsweredPreview,
    OptionsPreview,
}

pub(super) fn layer_bindings(app: &App, place: Place) -> Vec<Binding> {
    bindings_with_context(app, place, app.decision_context_hint)
}

fn bindings_with_context(app: &App, place: Place, decision_context_hint: bool) -> Vec<Binding> {
    let (show_discovery, show_details_hint) = match place {
        Place::Discovery => return DISCOVERY.to_vec(),
        Place::Keyboard => (false, false),
        Place::Footer { discovery, details } => (discovery, details),
        Place::TimelineFilter => {
            return vec![
                LOGS,
                FILTER_EVENTS.with_label("change", "change"),
                clear_hint(),
            ];
        }
        Place::Retry => return vec![RETRY],
        Place::FilePreview => return vec![OPEN.with_label("details", "details")],
        Place::WorkPreview => {
            let mut entries = vec![OPEN];
            if app.target().is_some_and(|target| !target.archived())
                && !action_items(app).is_empty()
            {
                entries.push(WORK_ACTIONS);
            }
            return entries;
        }
        Place::AnsweredPreview => {
            return if app.target().is_some_and(|target| !target.archived()) {
                vec![REOPEN]
            } else {
                vec![]
            };
        }
        Place::OptionsPreview if app.connection_notice().is_none() => {
            return vec![OPEN, WRITE_ANSWER];
        }
        Place::OptionsPreview => return vec![],
    };
    let mut entries = common_bindings(
        app,
        show_discovery,
        show_details_hint,
        decision_context_hint,
    );
    match app.top_layer() {
        Layer::Detail if app.loc.view == View::File => entries.push(DETAILS),
        Layer::Task
            if app
                .inspector
                .as_ref()
                .is_some_and(|t| t.file.is_some() || t.event_detail.is_some()) =>
        {
            entries.push(DETAILS)
        }
        Layer::RemoveLink
            if app
                .link_confirmation()
                .refusal
                .as_ref()
                .is_some_and(|r| r.code.is_some()) =>
        {
            entries.push(DETAILS)
        }
        _ => {}
    }
    if matches!(place, Place::Keyboard) {
        keyboard_bindings(app, entries)
    } else {
        footer_bindings(app, entries)
    }
}

fn common_bindings(
    app: &App,
    show_discovery: bool,
    show_details_hint: bool,
    decision_context_hint: bool,
) -> Vec<Binding> {
    if app.top_layer() == Layer::Browse && app.register_prompt {
        return vec![REGISTER_HERE, PROJECTS, QUIT, KEYS];
    }
    let mut entries = local(app, decision_context_hint);
    if app.top_layer() == Layer::Browse
        && let Some(target) = app.target()
    {
        if target.archived() {
            if target.root() {
                entries.insert(0, RESTORE_TASK);
            }
        } else {
            if !entries.iter().any(|b| b.action == WORK_ACTIONS.action)
                && !action_items(app).is_empty()
            {
                entries.push(WORK_ACTIONS);
            }
            if target.decision() {
                if target.record["resolution"] == "answered" {
                    entries.insert(1.min(entries.len()), REOPEN);
                } else if target.record["status"] != "closed" {
                    entries.insert(1.min(entries.len()), WRITE_ANSWER);
                }
            } else {
                if !entries
                    .iter()
                    .any(|binding| binding.action == STATUS.action)
                {
                    entries.push(STATUS);
                }
                entries.push(ADD_NOTE);
                if target.root() {
                    entries.push(APPEND_LOG);
                }
            }
            entries.push(EDIT_TASK);
        }
    }
    if app.top_layer() == Layer::Task
        && let Some(task) = &app.inspector
        && task.file.is_none()
        && task.event_detail.is_none()
        && task.tab != TaskTab::Work
    {
        if !action_items(app).is_empty() {
            entries.push(WORK_ACTIONS);
        }
        if task.tab != TaskTab::Files && task.record["archived"] != true {
            entries.extend([STATUS, ADD_NOTE, EDIT_TASK]);
            if task.can_append_log() && task.tab != TaskTab::Log {
                entries.push(APPEND_LOG);
            }
        }
    }
    if app.top_layer() == Layer::Decision && !action_items(app).is_empty() {
        entries.push(WORK_ACTIONS);
    }
    if app.top_layer() == Layer::Browse {
        entries.retain(|binding| binding.action != SEARCH.action);
        if show_details_hint && app.can_toggle_details() {
            entries.push(TOGGLE_DETAILS);
        }
        if show_discovery && !app.projects.is_empty() && !app.empty_project() {
            let at = entries
                .iter()
                .position(|b| b.action == REGISTER.action)
                .unwrap_or(entries.len());
            entries.splice(at..at, DISCOVERY);
        }
    }
    if app.top_layer() == Layer::Browse
        && app.can_register_here()
        && ![REOPEN.action, RESTORE_TASK.action, REGISTER.action]
            .iter()
            .any(|action| entries.iter().any(|binding| binding.action == *action))
    {
        entries.push(REGISTER_HERE);
    }
    if can_retry(app) {
        entries.push(RETRY);
    }
    if app.top_layer() != Layer::Keys && !text_focus(app) {
        entries.push(KEYS);
    }
    entries
}

impl Binding {
    fn matches(self, key: KeyEvent) -> bool {
        let modifiers = match key.code {
            Char(_) | BackTab => key.modifiers.difference(KeyModifiers::SHIFT),
            _ => key.modifiers,
        };
        self.key == key.code
            && self.modifiers.difference(if self.key == BackTab {
                KeyModifiers::SHIFT
            } else {
                KeyModifiers::NONE
            }) == modifiers
    }
}

fn direct_actions(app: &App) -> impl Iterator<Item = Binding> {
    let actions = action_items(app);
    WORK_DIRECT.iter().copied().filter(move |entry| {
        actions
            .iter()
            .any(|(binding, disabled)| binding.action == entry.action && disabled.is_none())
    })
}

fn keyboard_bindings(app: &App, mut entries: Vec<Binding>) -> Vec<Binding> {
    let layer = app.top_layer();
    let scrolling_review = layer == Layer::Review && app.review().viewport.max_scroll > 0;
    if text_focus(app) && (scrolling_review || app.list_page().is_some()) {
        entries.extend(
            MOVEMENT
                .iter()
                .copied()
                .filter(|b| matches!(b.key, PageUp | PageDown)),
        );
    }
    if app.revisions().is_some() {
        entries.extend([OPEN, MORE]);
    }
    if !text_focus(app)
        && matches!(
            layer,
            Layer::Browse
                | Layer::Task
                | Layer::Decision
                | Layer::Detail
                | Layer::Form
                | Layer::Search
        )
    {
        entries.push(SEARCH);
    }
    if chrome_active(app) {
        entries.extend([CONTROL_K, COMMANDS]);
        if matches!(layer, Layer::Browse | Layer::Task)
            && app
                .selected_file()
                .is_some_and(|file| file["task_id"].is_string())
            && !entries.iter().any(|entry| entry.action == OWNER.action)
        {
            entries.push(OWNER);
        }
    }
    match layer {
        Layer::Browse => {
            if app.can_toggle_details() {
                entries.push(TOGGLE_DETAILS);
            }
            entries.retain(|entry| !matches!(entry.action, Arrow(_)));
            entries.extend_from_slice(BROWSE);
            entries.extend_from_slice(BROWSE_NAVIGATION);
            let (left, right) = app.arrow_labels();
            entries.extend(
                [left, right]
                    .into_iter()
                    .filter_map(|(binding, active)| active.then_some(binding)),
            );
            entries.extend([SEGMENT, PREV_SEGMENT]);
            entries.extend(direct_actions(app));
            if app.loc.view == View::Timeline {
                entries.push(CLEAR);
            }
        }
        Layer::Task => {
            let task = app.inspector.as_ref().expect("task layer");
            if task.file.is_none() && task.event_detail.is_none() {
                entries.extend_from_slice(TASK_NAVIGATION);
                if task.page_entry().is_some() {
                    entries.push(MORE);
                }
                entries.extend(direct_actions(app));
                if task.tab != TaskTab::Files {
                    entries.extend(work_bindings(app));
                    if task.can_append_log() {
                        entries.push(APPEND_LOG);
                    }
                }
            }
        }
        Layer::Actions if app.link_choices().is_none() => {
            entries.extend(
                action_items(app)
                    .into_iter()
                    .filter_map(|(binding, disabled)| disabled.is_none().then_some(binding)),
            );
        }
        Layer::Actions => {
            if app.link_choices().is_some_and(|links| links.picker.more()) {
                entries.push(MORE);
            }
        }
        Layer::Form => {
            let Mode::Form(form) = &app.mode else {
                unreachable!("form layer")
            };
            if form.conflict().is_some() || form.blocked() {
                return entries;
            }
            if form.choosing_parent() {
                entries.extend([PARENT_UP, PARENT_DOWN, FORM_ENTER]);
            }
            entries.extend_from_slice(FORM_NAVIGATION);
            if !form.multiline() {
                entries.extend_from_slice(FORM_FIELD_ARROWS);
            }
            if form.choice_focus() {
                entries.extend([LEFT, FORM_CHANGE]);
                if form.event_focus() {
                    entries.push(TOGGLE);
                }
            }
            if form.enter_submits() {
                entries.push(FORM_SAVE);
            }
            if form.enter_inserts_newline() {
                entries.extend_from_slice(FORM_MULTILINE);
            }
            if form.disclosure_focus() || form.enter_advances() {
                entries.push(FORM_ENTER);
            }
        }
        Layer::Commands => entries.push(COMMAND_UP),
        Layer::Search => {
            entries.push(PREVIOUS_TAB);
            if app.search.as_ref().expect("search").can_filter() {
                entries.push(CLEAR_ONE);
                entries.push(CHOOSE);
            }
            entries.push(RESULT_UP);
            if !text_focus(app) {
                entries.push(LEFT);
                entries.push(MORE);
                entries.extend_from_slice(MOVEMENT);
            }
        }
        Layer::Review => {}
        Layer::Keys => entries.push(KEYS),
        Layer::Unavailable => {
            entries.push(UNAVAILABLE_BACK);
        }
        Layer::Projects => {
            entries.push(PROJECTS);
            entries.extend_from_slice(&BROWSE[command::SECTION_TASKS..=command::SECTION_FILES]);
        }
        Layer::Detail if app.loc.view == View::History => entries.extend([MORE, RETRY]),
        Layer::Detail if app.loc.view == View::File => {}
        Layer::Decision | Layer::Detail => entries.push(CLOSE),
        Layer::RemoveLink | Layer::Discard | Layer::MoveResult => {}
    }
    if matches!(layer, Layer::Task | Layer::Decision | Layer::Detail) {
        entries.extend_from_slice(&BROWSE[..6]);
        entries.extend([PROJECTS, NEW_TASK]);
        if layer != Layer::Task {
            entries.extend(list_tabs(app));
        }
    }
    if matches!(
        layer,
        Layer::Browse
            | Layer::Task
            | Layer::Projects
            | Layer::Unavailable
            | Layer::Actions
            | Layer::Keys
            | Layer::Decision
            | Layer::Detail
            | Layer::MoveResult
    ) {
        entries.extend_from_slice(MOVEMENT);
    }
    entries
}

pub(super) fn resolve(app: &App, key: KeyEvent) -> Option<Action> {
    resolve_with(app, key, &layer_bindings(app, Place::Keyboard))
}

fn resolve_with(app: &App, key: KeyEvent, entries: &[Binding]) -> Option<Action> {
    let layer = app.top_layer();
    if layer == Layer::Browse
        && app.unavailable_line_selected()
        && key.modifiers.is_empty()
        && matches!(key.code, Enter | Right)
    {
        return Some(Open);
    }
    let find = |key: KeyEvent| {
        entries
            .iter()
            .find(|entry| entry.matches(key))
            .map(|entry| entry.action)
    };
    if matches!(&app.mode, Mode::Form(form) if layer == Layer::Form && (form.conflict().is_some() || form.blocked()))
    {
        return find(key);
    }
    find(key)
        .or_else(|| arrow_fallback(app, key).and_then(find))
        .or_else(|| text_focus(app).then_some(Input))
}

/// The key an unbound arrow stands for: Left is Esc and Right is Enter, except where the
/// arrows are taken by text, a choice or a confirmation.
fn arrow_fallback(app: &App, key: KeyEvent) -> Option<KeyEvent> {
    let free = matches!(
        app.top_layer(),
        Layer::Browse
            | Layer::Task
            | Layer::Decision
            | Layer::Detail
            | Layer::Actions
            | Layer::Projects
            | Layer::Keys
            | Layer::MoveResult
    );
    if !free || text_focus(app) || !key.modifiers.is_empty() {
        return None;
    }
    let code = match key.code {
        Left => Esc,
        Right => Enter,
        KeyCode::Backspace
            if matches!(
                app.top_layer(),
                Layer::Task | Layer::Decision | Layer::Detail
            ) =>
        {
            Esc
        }
        _ => return None,
    };
    Some(KeyEvent::new(code, KeyModifiers::NONE))
}

pub(super) struct Shown {
    pub binding: Binding,
    pub id: HintId,
    pub label: String,
    pub short: String,
}

impl Shown {
    fn new(binding: Binding, id: HintId, dynamic: Option<String>) -> Self {
        let (label, short) = if let Some(label) = dynamic {
            let short = if id == HintId::Details {
                id.spec().short_label.to_owned()
            } else {
                label.clone()
            };
            (label, short)
        } else {
            let BindingName::Hint { id, label_override } = binding.name else {
                unreachable!("displayed hint")
            };
            let spec = id.spec();
            let (full, short) =
                label_override.map_or((spec.label, spec.short_label), |l| (l.full, l.short));
            (full.to_owned(), short.to_owned())
        };
        Self {
            binding,
            id,
            label,
            short,
        }
    }

    pub(super) fn preview(binding: Binding) -> Self {
        let id = match binding.hint().expect("preview hint") {
            HintId::Open => HintId::Enter,
            id => id,
        };
        Self::new(binding, id, None)
    }
}

fn hint_label(app: &App, binding: Binding) -> Option<String> {
    if binding.action == Action::ToggleDetails && !app.details_visible {
        return Some("show details".into());
    }
    if binding.action == Action::Run(Command::Owner)
        && app.inspector.is_none()
        && matches!(app.loc.view, View::AllFlows(_))
        && let Some(root) = app.selected()["budget_root"].as_str()
    {
        return Some(format!("open {root}"));
    }
    if binding.action == Action::Run(Command::Owner) {
        if app.on_decision_card()
            && let Some(owner) = app.loc.owner["parent"].as_str()
        {
            return Some(format!("open {owner}"));
        }
        let file = app
            .inspector
            .as_ref()
            .and_then(|task| task.file.as_ref())
            .map(|file| &file.row)
            .or_else(|| (app.loc.view == View::File).then_some(&app.loc.owner));
        if let Some(owner) = file.and_then(|row| row["task_id"].as_str()) {
            return Some(format!("open {owner}"));
        }
    }
    if binding.action == Action::Run(Command::Owner)
        && let Some(owner) = app
            .inspector
            .as_ref()
            .filter(|task| task.tab == crate::tui::app::TaskTab::Flow && task.file.is_none())
            .and_then(crate::tui::app::Inspector::budget_root)
    {
        return Some(format!("open {owner}"));
    }
    if binding.action == Action::Open
        && let Some(result) = &app.move_result
    {
        return Some(format!("open {}", result.id));
    }
    if binding.action == Action::Submit
        && let Mode::Form(form) = &app.mode
        && form.is_write(TaskWrite::Move)
    {
        let count = form.task.as_ref().expect("move form").branch_tasks();
        return Some(format!(
            "move {}",
            crate::presentation::counted(count, "task")
        ));
    }
    None
}

/// Footer chords with the arrow that stands for the key: `→/Enter`, `←/Esc`.
#[cfg(test)]
pub(super) fn hints(app: &App) -> Vec<Shown> {
    hints_for(app, true, true)
}

fn footer_bindings(app: &App, mut entries: Vec<Binding>) -> Vec<Binding> {
    use HintId as H;
    let layer = app.top_layer();
    if layer == Layer::Browse {
        if app.unavailable_line_selected() {
            entries.push(OPEN);
        } else if !app.enter_opens_row() {
            entries.retain(|b| b.action != Open);
        }
    }
    match layer {
        Layer::Browse
            if !app.register_prompt && !app.projects.is_empty() && !app.empty_project() =>
        {
            entries.retain(|b| !matches!(b.hint(), Some(H::Log | H::Move)));
            if app.loc.view == View::Workspace && app.rows.is_empty() {
                entries.retain(|b| b.hint() != Some(H::Details));
            } else if !matches!(app.loc.view, View::Projects(_)) {
                entries.push(PROJECTS);
            }
            if matches!(app.loc.view, View::AllTasks(_)) {
                entries.push(NEW_TASK);
            }
        }
        Layer::Task => {
            let task = app.inspector.as_ref().expect("task layer");
            if task.file.is_none() && task.event_detail.is_none() {
                entries.retain(|b| b.hint() != Some(H::Move));
                if matches!(task.tab, TaskTab::Work | TaskTab::Log)
                    && !entries.iter().any(|b| b.action == Open)
                {
                    entries.push(OPEN);
                }
                if !task.selected_opens() {
                    entries.retain(|b| b.action != Open);
                }
                if task.tab == TaskTab::Log {
                    entries.push(DETAILS);
                }
            }
            for b in &mut entries {
                if b.action == Escape {
                    *b = DECISION_BACK;
                }
            }
        }
        Layer::Detail if app.loc.view == View::HistoryEvent => entries = vec![DECISION_BACK, KEYS],
        Layer::MoveResult => entries.push(MOVE),
        Layer::Form if matches!(&app.mode,Mode::Form(f) if f.choosing_parent()) => {
            entries.extend([
                FORM_ENTER.with_label("choose", "choose"),
                MOVE.with_label("parents", "parents"),
            ]);
        }
        _ => {}
    }
    let typing = text_focus(app);
    if (!typing || layer == Layer::Search)
        && let Some(page) = app.list_page().filter(|page| page.more())
    {
        let on_row = app.load_more_focused();
        if on_row {
            entries.retain(|b| b.action != Open && !matches!(b.hint(), Some(H::Fold | H::Parent)));
        }
        if page.loading() {
            entries.retain(|b| b.hint() != Some(H::More));
        } else {
            if !typing {
                entries.push(MORE);
            }
            if on_row {
                let label = H::More.spec().label;
                entries.push(OPEN.with_label(label, label));
            }
        }
    }
    let mut seen = Vec::new();
    entries.retain(|b| {
        if seen.contains(&b.hint()) {
            return false;
        }
        seen.push(b.hint());
        true
    });
    if app.connection_notice().is_some() {
        entries.retain(|entry| {
            !(is_write(entry.action) || app.top_layer() == Layer::Review && entry.action == Submit)
        });
    }
    entries
}

#[cfg(test)]
pub(super) fn hints_for(app: &App, show_discovery: bool, show_details_hint: bool) -> Vec<Shown> {
    frame_hints(
        app,
        show_discovery,
        show_details_hint,
        app.decision_context_hint,
    )
}

pub(super) fn frame_hints(
    app: &App,
    show_discovery: bool,
    show_details_hint: bool,
    decision_context_hint: bool,
) -> Vec<Shown> {
    use HintId as H;
    let entries = bindings_with_context(
        app,
        Place::Footer {
            discovery: show_discovery,
            details: show_details_hint,
        },
        decision_context_hint,
    );
    let keys = bindings_with_context(app, Place::Keyboard, decision_context_hint);
    let arrow = |arrow: KeyCode, key: KeyCode| {
        let (arrow, key) = (
            KeyEvent::new(arrow, KeyModifiers::NONE),
            KeyEvent::new(key, KeyModifiers::NONE),
        );
        let action = resolve_with(app, key, &keys);
        arrow_fallback(app, arrow).is_some()
            && action.is_some()
            && resolve_with(app, arrow, &keys) == action
    };
    let (right_opens, left_closes) = (arrow(Right, Enter), arrow(Left, Esc));
    entries
        .into_iter()
        .filter_map(|binding| {
            let id = match binding.hint()? {
                H::Open if !right_opens => H::Enter,
                H::LeaveEsc if left_closes => H::BackEsc,
                H::BackEsc if !left_closes => H::LeaveEsc,
                id => id,
            };
            Some(Shown::new(binding, id, hint_label(app, binding)))
        })
        .collect()
}

/// Actions that send a write to the daemon; they stay disabled while it is unreachable.
pub(super) fn is_write(action: Action) -> bool {
    matches!(action, Menu(_) | Actions) || matches!(action, Run(cmd) if cmd.is_write())
}

type HelpEntry = (&'static str, &'static str);
pub(super) fn keys_help() -> Vec<(&'static str, Vec<HelpEntry>)> {
    let extra: &[(&str, &[HelpEntry])] = &[
        (
            "Views",
            &[
                ("1 2 3 4 5 6", "open a view"),
                ("Tab Shift+Tab", "next / previous project"),
                (CONTROL_K.chord(), "commands"),
                (PROJECT_PICKER.chord(), "project picker"),
            ],
        ),
        (
            "Lists",
            &[
                ("j k", "move"),
                ("g G", "first / last row"),
                ("Home End", "first / last row"),
                ("PgUp PgDn", "ten rows, or scroll an open record"),
                (PREV_SEGMENT.chord(), "previous segment"),
                (PREVIOUS_TAB.chord(), "previous part of an open task"),
            ],
        ),
        (
            "Tasks",
            &[
                (ADD_SUBTASK.chord(), "add a subtask"),
                (LINK_TASK.chord(), "add a link"),
                (MOVE_TASK.chord(), "move"),
                (ARCHIVE_TASK.chord(), "archive the branch"),
            ],
        ),
        (
            "Forms",
            &[
                (PREVIOUS_TAB.chord(), "previous field"),
                (
                    MOVE.chord(),
                    "line up or down (multiline) / previous or next field",
                ),
                ("Alt+Enter Shift+Enter", "new line"),
                ("Ctrl+U", "clear the field"),
            ],
        ),
        (
            "Global",
            &[
                (UNAVAILABLE_BACK.chord(), "back"),
                (INTERRUPT.chord(), "quit"),
            ],
        ),
    ];
    extra
        .iter()
        .map(|&(group, rows)| {
            (
                group,
                HINTS
                    .iter()
                    .filter(|h| h.group == group && !h.help.is_empty())
                    .map(|h| (h.help_key, h.help))
                    .chain(rows.iter().copied())
                    .collect(),
            )
        })
        .collect()
}
