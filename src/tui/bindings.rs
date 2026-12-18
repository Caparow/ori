use super::app::{App, InspectorAction, Layer, Mode, TaskTab, View};
use super::{Command, Navigation};
use crate::tui::form::{FieldKind, FormKind};
use crossterm::event::KeyCode::{
    self, BackTab, Char, Down, End, Enter, Esc, Home, Left, PageDown, PageUp, Right, Tab, Up,
};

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
    Details,
    Submit,
    Input,
    Newline,
    SaveMine,
    UseSaved,
    Reload,
}

#[derive(Clone, Copy)]
pub(super) struct Binding {
    pub key: KeyCode,
    pub modifiers: KeyModifiers,
    pub chord: &'static str,
    pub label: &'static str,
    pub action: Action,
}

use Action::*;

const fn bind(key: KeyCode, chord: &'static str, label: &'static str, action: Action) -> Binding {
    Binding {
        key,
        modifiers: KeyModifiers::NONE,
        chord,
        label,
        action,
    }
}

const fn control(key: char, chord: &'static str, label: &'static str, action: Action) -> Binding {
    Binding {
        modifiers: KeyModifiers::CONTROL,
        ..bind(Char(key), chord, label, action)
    }
}

macro_rules! binding_tables {
    ($( $heading:literal => { $( $name:ident: $kind:ident = $value:expr; )* } ),+ $(,)?) => {
        $( $( const $name: binding_tables!(@type $kind) = $value; )* )*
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
        BROWSE: table = &[
            bind(Char('1'), "1", "Needs you", Run(Command::Navigate(Navigation::NeedsYou))),
            bind(Char('2'), "2", "Decisions", Run(Command::Navigate(Navigation::WorkspaceDecisions))),
            bind(Char('3'), "3", "Timeline", Run(Command::Navigate(Navigation::WorkspaceTimeline))),
            bind(Char('4'), "4", "All tasks", Run(Command::Navigate(Navigation::WorkspaceTasks))),
            bind(Char('5'), "5", "All flows", Run(Command::Navigate(Navigation::WorkspaceFlows))),
            bind(Char('6'), "6", "All projects", Run(Command::Navigate(Navigation::ActiveProjects))),
            PROJECTS,
            REGISTER,
            QUIT,
            MORE,
            bind(Char('t'), "t", "project tasks", Run(Command::Navigate(Navigation::Tree))),
            bind(Char('A'), "A", "project files", Run(Command::Navigate(Navigation::ProjectFiles))),
        ];
        PROJECTS: key = bind(Char('p'), "p", "projects", Projects);
        REGISTER: key = bind(Char('R'), "R", "register a project", Run(Command::Navigate(Navigation::Register)));
        REGISTER_HERE: key = bind(Char('R'), "R", "register this directory", REGISTER.action);
        SEARCH: key = bind(Char('/'), "/", "search", Run(Command::Search));
        RETRY: key = bind(Char('r'), "r", "retry", Run(Command::Refresh));
        BACK: key = bind(Esc, "esc", "back", Run(Command::Navigate(Navigation::Back)));
        KEYS: key = bind(Char('?'), "?", "keys", Run(Command::Help));
        QUIT: key = bind(Char('q'), "q", "quit", Run(Command::Quit));
        MORE: key = bind(Char(']'), "]", "load more", Run(Command::More));
        INTERRUPT: key = control('c', "ctrl-c", "exit", Run(Command::Quit));
        ARCHIVED: key = bind(Char('X'), "X", "archived tasks", Run(Command::Navigate(Navigation::Tasks(crate::tui::app::TaskFilter::Archived))));
        BROWSE_NAVIGATION: table = &[
            RETRY, NEXT_TAB, PREVIOUS_TAB, LEFT, FOLD, BACK,
            bind(KeyCode::Backspace, "backspace", "back", BACK.action),
        ];
        PICKER: table = &[
            bind(Enter, "enter", "open project", Open),
            MOVE,
            REGISTER,
            CLOSE,
        ];
        HELP: table = &[CLOSE, bind(Down, "↑↓", "scroll", Move(1))];
    },
    "Lists" => {
        OPEN: key = bind(Enter, "enter", "open", Open);
        MOVE: key = bind(Down, "↑↓", "move", Move(1));
        MOVEMENT: table = &[
            MOVE,
            bind(Up, "↑", "move up", Move(-1)),
            bind(Char('j'), "j", "move down", Move(1)),
            bind(Char('k'), "k", "move up", Move(-1)),
            bind(PageDown, "pgdn", "next page", Move(10)),
            bind(PageUp, "pgup", "previous page", Move(-10)),
            bind(Home, "home", "first row", Move(isize::MIN)),
            bind(End, "end", "last row", Move(isize::MAX)),
        ];
        SEGMENT: key = bind(Char('v'),"v","next segment",Action::Segment(1));
        PREV_SEGMENT: key = bind(Char('V'),"V","previous segment",Action::Segment(-1));
        NEXT_TAB: key = bind(Tab, "tab", "next tab", Action::Tab(1));
        PREVIOUS_TAB: key = Binding {
            modifiers: KeyModifiers::SHIFT,
            ..bind(BackTab, "shift-tab", "previous tab", Action::Tab(-1))
        };
        LEFT: key = bind(Left, "←", "collapse", Arrow(false));
        FOLD: key = bind(Right, "←→", "fold", Arrow(true));
        PROJECT_FILTER: key = bind(Char('f'), "f", "filter", Run(Command::Navigate(Navigation::FilterTree)));
        FILTER_EVENTS: key = bind(Char('f'), "f", "filter", Run(Command::Navigate(Navigation::FilterTimeline)));
        CLEAR: key = bind(Char('x'), "x", "clear filters", ClearFilter);
        DETAILS: key = bind(Char('i'), "i", "details", Details);
        ANSWER_OR_OPEN: key = bind(Enter, "enter", "answer or open", Open);
        OPEN_TASK: key = bind(Enter, "enter", "open task", Open);
        OPEN_FLOW: key = bind(Enter, "enter", "open flow tab", Open);
        TOGGLE: key = bind(Char(' '),"space","toggle",Arrow(true));
        FLOW_SEGMENT: key = bind(Tab, "tab", "next segment", Action::Tab(1));
        WORKSPACE_FILTER: key = bind(Char('f'), "f", "filter", Run(Command::Navigate(Navigation::WorkspaceFilters)));
        APPLY_FILTER: key = bind(Enter, "enter", "apply", Open);
        COLLECTION_TAB: key = bind(Tab, "tab", "next segment", Action::Tab(1));
        PROJECT_FILTER_TAB: key = bind(Tab, "tab", "next segment", Action::Tab(1));
        SEARCH_INPUT: table = &[
            bind(Enter, "enter", "open", Open),
            bind(Down, "↑↓", "results", Move(1)),
            bind(Tab, "tab", "scope, mode, closed", Action::Tab(1)),
            FORM[2],
            CLOSE,
        ];
        CLOSE: key = bind(Esc, "esc", "close", Escape);
    },
    "Tasks" => {
        WORK: table = &[
            NEXT_TAB,
            STATUS,
            bind(Char('a'), "a", "actions", Actions),
            bind(Char('c'), "c", "add note", Run(Command::Note)),
            bind(Char('e'), "e", "edit", Menu(TaskAction::Edit)),
            CLOSE,
            DETAILS,
        ];
        WORK_DIRECT: table = &[
            bind(Char('n'), "n", "add a subtask", Menu(TaskAction::Add)),
            bind(Char('k'), "k", "link to another task", Menu(TaskAction::Link)),
            bind(Char('m'), "m", "move", Menu(TaskAction::Move)),
        ];
        APPEND_LOG: key = bind(Char('L'), "L", "append log", Run(Command::AppendLog));
        MENU: table = &[
            bind(Enter, "enter", "choose", Open),
            MOVE,
            CLOSE,
            bind(Char('e'), "e", "Edit fields", Menu(TaskAction::Edit)),
            bind(Char('n'), "n", "Add a subtask", Menu(TaskAction::Add)),
            bind(Char('k'), "k", "Link to another task", Menu(TaskAction::Link)),
            bind(Char('u'), "u", "Remove a link…", Menu(TaskAction::Unlink)),
            bind(
                Char('m'),
                "m",
                "Move to another parent or project",
                Menu(TaskAction::Move),
            ),
            bind(Char('x'), "x", "Archive branch", Menu(TaskAction::Archive)),
            bind(Char('R'), "R", "Restore branch", Menu(TaskAction::Restore)),
        ];
        STATUS: key = bind(Char('s'), "s", "status", Run(Command::Status));
        LINKS: key = bind(Char('x'), "x", "remove link", RemoveLink);
        NEW_TASK: key = bind(Char('N'), "N", "new task", Run(Command::Navigate(Navigation::NewProjectTask)));
        ARTIFACT_DETAILS: key = bind(Enter, "enter", "details", Open);
        SAVE_FILE: key = bind(Char('s'), "s", "save a copy", Run(Command::SaveCopy));
        OWNER: key = bind(Char('o'), "o", "open", Run(Command::Owner));
        TASK_NAVIGATION: table = &[OPEN, PREVIOUS_TAB, LEFT, FOLD, DETAILS, CLEAR, RETRY];
        DECISION: table = &[
            bind(Enter, "enter", "choose", Open),
            MOVE,
            bind(Char('w'), "w", "write an answer", Run(Command::Answer)),
            bind(Char('+'), "+", "whole context", Run(Command::Context)),
            bind(Char('h'), "h", "history", Run(Command::Navigate(Navigation::History))),
            bind(Esc, "esc", "back", Escape),
        ];
        FORM: table = &[
            control('s', "ctrl-s", "save", Submit),
            bind(Tab, "tab", "next field", Action::Tab(1)),
            bind(Right, "←→", "change", Arrow(true)),
            bind(Esc, "esc", "cancel", Escape),
        ];
        FORM_NAVIGATION: table = &[
            PREVIOUS_TAB, RELOAD,
            bind(Down, "↓", "next field", Action::Tab(1)),
            bind(Up, "↑", "previous field", Action::Tab(-1)),
        ];
        RELOAD: key = control('r', "ctrl-r", "reload", Reload);
        EDIT_CONFLICT: table = &[
            control('o', "ctrl-o", "save mine", SaveMine),
            control('r', "ctrl-r", "use saved", UseSaved),
            FORM[3],
        ];
        STATUS_FORM: table = &[
            bind(Enter, "enter", "change status", Submit),
            bind(Right, "←→", "status", Arrow(true)),
            FORM[1], FORM[3],
        ];
        STATUS_RETRY: key = bind(Enter, "enter", "retry", Submit);
        MOVE_RESULT: table = &[
            bind(Enter, "enter", "open the new ID", Open),
            bind(Esc, "esc", "done", Escape),
        ];
        NEWLINE: key = bind(Enter, "enter", "new line", Newline);
        FORM_ENTER: key = bind(Enter, "enter", "next field or save", Open);
        FORM_MULTILINE: table = &[
            Binding { chord: "alt-enter", modifiers: KeyModifiers::ALT, ..NEWLINE },
            Binding { chord: "shift-enter", modifiers: KeyModifiers::SHIFT, ..NEWLINE },
        ];
        REVIEW: table = &[
            bind(Enter, "enter", "record answer", Open),
            bind(Esc, "esc", "back to options", Escape),
        ];
        WRITTEN: table = &[
            control('s', "ctrl-s", "record answer", Submit),
            NEWLINE,
            bind(Tab, "tab", "reason", Action::Tab(1)),
            DECISION[5],
        ];
        DISCARD: table = &[
            bind(Enter, "enter", "discard", Open),
            bind(Esc, "esc", "keep editing", Escape),
        ];
        CONFIRM_LINK: table = &[
            bind(Enter, "enter", "remove link", Open),
            bind(Esc, "esc", "keep", Escape),
        ];
    },
}

pub(super) fn interrupts(key: KeyEvent) -> bool {
    INTERRUPT.matches(key)
}

pub(super) fn action_items(app: &App) -> Vec<(Binding, Option<&'static str>)> {
    let Some(task) = &app.inspector else {
        return Vec::new();
    };
    let archived = task.record["archived"] == true || task.record["ancestor_historical"] == true;
    let root = task.record["parent"].is_null();
    MENU.iter()
        .copied()
        .filter_map(|binding| {
            let Action::Menu(key) = binding.action else {
                return None;
            };
            if archived {
                return (key == TaskAction::Restore).then_some((
                    binding,
                    (!root).then_some("Open the root task to restore this branch."),
                ));
            }
            if key == TaskAction::Restore
                || (key == TaskAction::Unlink
                    && task.record["counts"]["links"].as_u64().unwrap_or(0) == 0
                    && !task
                        .actions()
                        .any(|action| matches!(action, InspectorAction::Link(_))))
            {
                return None;
            }
            let disabled = match key {
                TaskAction::Archive if !root => Some("Only top-level tasks can be archived"),
                _ => None,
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
        task.record["archived"] != true
            || !matches!(
                binding.action,
                Menu(TaskAction::Edit) | Run(Command::Status | Command::Note)
            )
    })
}

fn has_decision_context(app: &App) -> bool {
    app.decision_expanded || app.decision_context_hint
}

pub(super) fn list_tabs(app: &App) -> [Binding; 2] {
    if app.project_tab().is_none()
        && matches!(
            app.loc.view,
            View::Inbox(_)
                | View::AllTasks(_)
                | View::AllFlows(_)
                | View::Projects
                | View::ActiveProjects
        )
    {
        [
            Binding {
                label: "next segment",
                ..NEXT_TAB
            },
            Binding {
                label: "previous segment",
                ..PREVIOUS_TAB
            },
        ]
    } else {
        [NEXT_TAB, PREVIOUS_TAB]
    }
}

fn local(app: &App) -> Vec<Binding> {
    match app.top_layer() {
        Layer::Keys => return HELP.to_vec(),
        Layer::Discard => return DISCARD.to_vec(),
        Layer::RemoveLink => return CONFIRM_LINK.to_vec(),
        Layer::Review => return REVIEW.to_vec(),
        Layer::Actions => {
            if app.link_choices().is_none()
                && action_items(app)
                    .get(app.action_selection())
                    .is_some_and(|(_, disabled)| disabled.is_some())
            {
                return MENU[1..3].to_vec();
            }
            return MENU[..3].to_vec();
        }
        Layer::Projects => return PICKER.to_vec(),
        Layer::Form => {
            let Mode::Form(form) = &app.mode else {
                unreachable!("form layer")
            };
            if form.kind == FormKind::Answer {
                match form.focused_kind() {
                    Some(FieldKind::Multiline) => return WRITTEN.to_vec(),
                    Some(FieldKind::Text) => return vec![WRITTEN[0], FORM[1], WRITTEN[3]],
                    _ => {}
                }
            }
            use super::form::TaskWrite;
            if form.conflict().is_some() {
                return EDIT_CONFLICT.to_vec();
            }
            let mut bindings = if form.kind == FormKind::Answer {
                vec![WRITTEN[0], FORM[1], WRITTEN[3]]
            } else if form.is_write(TaskWrite::Status) {
                if form.error.is_empty() {
                    STATUS_FORM.to_vec()
                } else {
                    vec![STATUS_RETRY, FORM[3]]
                }
            } else if form.blocked() {
                vec![FORM[3]]
            } else {
                let mut entries = FORM.to_vec();
                entries[0].label = form.submit_label;
                if form.kind == FormKind::TimelineFilter && form.choice_focus() {
                    entries[2] = TOGGLE;
                    entries.insert(
                        2,
                        Binding {
                            chord: "↑↓←→",
                            label: "move",
                            ..FORM[2]
                        },
                    );
                }
                if form.fields.len() == 1 {
                    entries.remove(1);
                }
                entries
            };
            if !form.choice_focus() {
                bindings.retain(|binding| !matches!(binding.action, Arrow(_)));
            }
            if form.can_toggle_code() {
                bindings.push(DETAILS);
            }
            return bindings;
        }
        Layer::Filter => return vec![APPLY_FILTER, CLOSE],
        Layer::MoveResult => return MOVE_RESULT.to_vec(),
        Layer::Search => {
            let search = app.search.as_ref().expect("search layer");
            return SEARCH_INPUT
                .iter()
                .copied()
                .filter(|entry| match entry.action {
                    Open | Move(_) => search.results.len() > 0,
                    Arrow(_) => search.can_change_setting(),
                    _ => true,
                })
                .collect();
        }
        _ => {}
    }
    if app.top_layer() == Layer::Task {
        if selected_link(app) {
            return vec![LINKS, OPEN, CLOSE];
        }
        let task = app.inspector.as_ref().expect("task layer");
        if let Some(file) = &task.file {
            return file_hints(&file.row);
        }
        if task.event_detail.is_some() {
            return vec![DECISION[5]];
        }
        return match task.tab {
            TaskTab::Work => std::iter::once(Binding {
                label: "navigate",
                ..MOVE
            })
            .filter(|_| task.actions().next().is_some())
            .chain(work_bindings(app))
            .filter(|binding| binding.action != Details || task.selected_action().is_some())
            .collect(),
            TaskTab::Files => {
                let file = task.selected_file();
                let mut entries = Vec::new();
                if let Some(row) = &file {
                    entries.push(ARTIFACT_DETAILS);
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
                vec![
                    Binding {
                        label: "scroll",
                        ..MOVE
                    },
                    NEXT_TAB,
                    other,
                    CLOSE,
                ]
            }
            TaskTab::Timeline => vec![OPEN, NEXT_TAB, DETAILS, CLOSE],
            TaskTab::Decisions => vec![OPEN, NEXT_TAB, CLOSE],
        };
    }
    match app.loc.view {
        View::Workspace
        | View::AllTasks(_)
        | View::AllFlows(_)
        | View::Projects
        | View::ActiveProjects
            if app.overview.is_some() && app.projects.is_empty() =>
        {
            vec![REGISTER_HERE, QUIT]
        }
        View::Workspace if app.rows.is_empty() => {
            vec![
                Binding {
                    label: "all tasks",
                    ..BROWSE[3]
                },
                Binding {
                    label: "timeline",
                    ..BROWSE[2]
                },
                SEARCH,
            ]
        }
        View::Workspace => vec![ANSWER_OR_OPEN, MOVE, PROJECTS, SEARCH],
        View::File => file_hints(&app.loc.owner),
        View::Inbox(state) => {
            let open = if state == crate::tui::app::DecisionFilter::Answered {
                OPEN
            } else {
                ANSWER_OR_OPEN
            };
            let [next, previous] = list_tabs(app);
            if app.project_tab().is_some() {
                vec![open, next, SEGMENT, PREV_SEGMENT, previous]
            } else {
                vec![open, next, previous]
            }
        }
        View::Timeline => {
            let mut bindings = if app.rows.is_empty() {
                vec![FILTER_EVENTS]
            } else {
                vec![OPEN_TASK, DETAILS, FILTER_EVENTS, MOVE]
            };
            if app.filters_active() {
                bindings.push(CLEAR);
            }
            if app.project_tab().is_some() {
                bindings.insert(usize::from(!app.rows.is_empty()), NEXT_TAB);
            }
            bindings
        }
        View::Tree(_) => {
            if app.empty_project() {
                vec![NEW_TASK, PROJECTS]
            } else {
                let mut bindings = Vec::new();
                if !app.rows.is_empty() {
                    bindings.extend([OPEN, FOLD]);
                    let row = app.selected();
                    if super::app::owner_id(&row).is_string()
                        && row["archived"] != true
                        && row["type"] != "decision"
                    {
                        bindings.push(STATUS);
                    }
                }
                bindings.extend([NEW_TASK, NEXT_TAB, SEGMENT, PROJECT_FILTER, PREV_SEGMENT]);
                if app.filters_active() {
                    bindings.push(CLEAR);
                }
                bindings
            }
        }
        View::AllTasks(_) => {
            let mut bindings = vec![OPEN, WORKSPACE_FILTER];
            if app.filters_active() {
                bindings.push(CLEAR);
            }
            bindings.extend([COLLECTION_TAB, FOLD]);
            bindings
        }
        View::AllFlows(_) => vec![OPEN_FLOW, FLOW_SEGMENT, MOVE],
        View::ProjectFiles => {
            let mut hints = vec![ARTIFACT_DETAILS, NEXT_TAB];
            if app.selected()["source"] == "stored" {
                hints.push(SAVE_FILE);
            }
            hints
        }
        View::Projects | View::ActiveProjects => {
            vec![PICKER[0], REGISTER, PROJECT_FILTER_TAB]
        }
        View::Decision if app.loc.owner["resolution"] == "answered" => {
            let mut hints = Vec::new();
            if has_decision_context(app) {
                hints.push(DECISION[3]);
            }
            hints.push(DECISION[4]);
            if app.loc.owner["parent"].is_string() {
                hints.push(OWNER);
            }
            hints.push(DECISION[5]);
            hints
        }
        View::Decision => DECISION
            .iter()
            .copied()
            .filter(|binding| match binding.action {
                Open | Move(_) => !app.rows.is_empty() && !app.decision_expanded,
                Run(Command::Answer) => app.can_answer_decision() && !app.decision_expanded,
                Run(Command::Context) => has_decision_context(app),
                _ => true,
            })
            .collect(),
        View::History => {
            let mut hints = Vec::new();
            if !app.rows.is_empty() {
                hints.extend([
                    Binding {
                        label: "view event",
                        ..OPEN
                    },
                    DETAILS,
                ]);
            }
            if app.rows.len() > 1 {
                hints.push(MOVE);
            }
            hints.push(DECISION[5]);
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
    entries.push(DECISION[5]);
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
        Layer::Filter => true,
        _ => false,
    }
}

pub(super) fn can_retry(app: &App) -> bool {
    if text_focus(app) {
        return false;
    }
    if app.connection_notice().is_some() || app.overview_error.is_some() {
        return true;
    }
    let view_error = app.retryable_view_error();
    let project_error = app
        .sidebar_selection()
        .and_then(|index| app.projects.get(index))
        .or(app.loc.project.as_ref())
        .is_some_and(|project| app.project_error(project).is_some());
    let browse_error =
        view_error || app.loc.owner["unavailable_notice"].is_string() || project_error;
    match app.top_layer() {
        Layer::Browse | Layer::Projects => browse_error || app.preview_failed(),
        Layer::Decision => view_error,
        Layer::Detail if app.loc.view == View::History => view_error,
        Layer::Task => {
            view_error
                || app
                    .inspector
                    .as_ref()
                    .is_some_and(|task| task.file.is_none() && !task.error.is_empty())
        }
        Layer::Detail
        | Layer::Filter
        | Layer::Form
        | Layer::Search
        | Layer::MoveResult
        | Layer::Review
        | Layer::Actions
        | Layer::RemoveLink
        | Layer::Discard
        | Layer::Keys => false,
    }
}

pub(super) fn hints(app: &App) -> Vec<Binding> {
    let mut entries = local(app);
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

pub(super) fn resolve(app: &App, key: KeyEvent) -> Option<Action> {
    let layer = app.top_layer();
    let mut entries = hints(app);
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
    match layer {
        Layer::Browse => {
            entries.extend(BROWSE.iter().copied().filter(|binding| {
                !matches!(app.loc.view, View::AllFlows(_)) || binding.action != Run(Command::More)
            }));
            entries.extend_from_slice(BROWSE_NAVIGATION);
            if app.loc.view == View::Timeline {
                entries.push(CLEAR);
            }
            if matches!(app.loc.view, View::Tree(_)) {
                entries.push(ARCHIVED);
            }
        }
        Layer::Task => {
            let task = app.inspector.as_ref().expect("task layer");
            if task.file.is_some() || task.event_detail.is_some() {
                entries.push(DETAILS);
            } else {
                entries.extend(
                    TASK_NAVIGATION
                        .iter()
                        .copied()
                        .filter(|entry| entry.action != ClearFilter || app.filters_active()),
                );
                if task.page_entry().is_some() {
                    entries.push(MORE);
                }
                if task.tab == TaskTab::Work {
                    entries.extend(work_bindings(app));
                    entries.extend_from_slice(WORK_DIRECT);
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
        Layer::Actions => {}
        Layer::Form => {
            let Mode::Form(form) = &app.mode else {
                unreachable!("form layer")
            };
            if form.conflict().is_some() || form.blocked() {
                return entries
                    .iter()
                    .find(|entry| entry.matches(key))
                    .map(|entry| entry.action);
            }
            if form.choosing_parent() {
                entries.extend([
                    bind(Up, "↑", "previous parent", Move(-1)),
                    bind(Down, "↓", "next parent", Move(1)),
                    FORM_ENTER,
                ]);
            }
            entries.extend_from_slice(FORM_NAVIGATION);
            if form.choice_focus() {
                entries.extend([LEFT, FORM[2]]);
                if form.kind == FormKind::TimelineFilter {
                    entries.push(TOGGLE);
                }
            }
            if form.is_write(super::form::TaskWrite::Status) {
                entries.push(FORM[0]);
            }
            if form.multiline() {
                if form.plain_enter_newline() {
                    entries.push(NEWLINE);
                }
                entries.extend_from_slice(FORM_MULTILINE);
            }
            if form.disclosure_focus() || form.enter_advances() {
                entries.push(FORM_ENTER);
            }
        }
        Layer::Filter => {}
        Layer::Search => {
            entries.push(PREVIOUS_TAB);
            entries.push(bind(Up, "↑↓", "results", Move(-1)));
            if !text_focus(app) {
                entries.push(LEFT);
                entries.push(MORE);
                entries.extend_from_slice(MOVEMENT);
            }
        }
        Layer::Review => entries.push(RELOAD),
        Layer::Keys => entries.push(KEYS),
        Layer::Projects => {
            entries.push(PROJECTS);
            entries.extend_from_slice(&BROWSE[3..6]);
        }
        Layer::Detail if app.loc.view == View::History => entries.extend([MORE, RETRY]),
        Layer::Detail if app.loc.view == View::File => entries.push(DETAILS),
        Layer::Decision | Layer::Detail => entries.push(CLOSE),
        Layer::RemoveLink
            if app
                .link_confirmation()
                .refusal
                .as_ref()
                .is_some_and(|r| r.code.is_some()) =>
        {
            entries.push(DETAILS)
        }
        Layer::RemoveLink | Layer::Discard | Layer::MoveResult => {}
    }
    if matches!(
        layer,
        Layer::Browse
            | Layer::Task
            | Layer::Projects
            | Layer::Actions
            | Layer::Keys
            | Layer::Decision
            | Layer::Detail
            | Layer::MoveResult
    ) {
        entries.extend_from_slice(MOVEMENT);
    }
    entries
        .iter()
        .find(|entry| entry.matches(key))
        .map(|entry| entry.action)
        .or_else(|| text_focus(app).then_some(Input))
}

type HelpEntry = (&'static str, &'static str);

pub(super) const KEYS_HELP: &[(&str, &[HelpEntry])] = &[
    (
        "Views",
        &[
            ("1 2 3", "needs you, decisions, timeline"),
            ("4 5 6", "all tasks, all flows, all projects"),
            ("p", "projects"),
            ("tab", "segments in workspace lists"),
            ("/", "search"),
            ("esc", "back"),
            ("q", "quit"),
        ],
    ),
    (
        "Lists",
        &[
            ("↑↓ j k", "move (k outside task Work)"),
            ("enter", "open or answer"),
            ("←→", "fold a branch"),
            ("tab", "tabs in projects and tasks"),
            ("shift-tab", "reverse Tab"),
            ("v V", "next segment / previous (project)"),
            ("f", "filter"),
            ("i", "details"),
        ],
    ),
    (
        "Tasks",
        &[
            ("s", "change status (task)"),
            ("a", "actions"),
            ("e", "edit"),
            ("c", "add note"),
            ("n", "add a subtask"),
            ("N", "new top-level task"),
            ("L", "append log"),
            ("k", "link (task Work)"),
            ("m", "move"),
        ],
    ),
    (
        "More",
        &[
            ("t A", "project tasks, files"),
            ("R", "register"),
            ("]", "load more"),
            ("x", "clear filter, remove link, archive"),
            ("X", "archived tasks"),
            ("pgup pgdn", "page"),
            ("home end", "first or last"),
            ("u", "remove link"),
            ("s", "save a copy (file)"),
            ("o", "open owner"),
            ("w", "write answer"),
            ("+", "whole context"),
            ("h", "history"),
        ],
    ),
    (
        "Forms and confirm",
        &[
            ("space", "toggle event group"),
            ("ctrl-s", "save or apply"),
            ("ctrl-r", "reload"),
            ("ctrl-o", "save mine"),
            ("alt-enter", "new line"),
            ("shift-enter", "new line"),
        ],
    ),
    (
        "Global",
        &[
            ("?", "keys"),
            ("r", "retry"),
            ("backspace", "back"),
            ("ctrl-c", "exit"),
        ],
    ),
];
