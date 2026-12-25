use super::app::{App, InspectorAction, Layer, Mode, ProjectSegment, TaskTab, View};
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
        BROWSE: table = &[
            bind(Char('1'), "1", "Needs you", Run(Command::Navigate(Navigation::NeedsYou))),
            bind(Char('2'), "2", "Decisions", Run(Command::Navigate(Navigation::WorkspaceDecisions))),
            NAV_TIMELINE,
            NAV_ALL_TASKS,
            bind(Char('5'), "5", "All flows", Run(Command::Navigate(Navigation::WorkspaceFlows))),
            bind(Char('6'), "6", "All projects", Run(Command::Navigate(Navigation::FilesOrProjects))),
            PROJECTS,
            bind(Char('P'), "P", "project picker", Projects),
            NEW_TASK,
            REGISTER,
            QUIT,
            MORE,
            bind(Char('t'), "t", "project tasks", Run(Command::Navigate(Navigation::Tree))),
            bind(Char('A'), "A", "project files", Run(Command::Navigate(Navigation::ProjectFiles))),
        ];
        PROJECTS: key = bind(Char('p'), "p", "projects", Run(Command::Navigate(Navigation::Projects(ProjectSegment::Registered))));
        REGISTER: key = bind(Char('R'), "R", "register", Run(Command::Navigate(Navigation::Register)));
        REGISTER_HERE: key = bind(Char('R'), "R", "register this directory", REGISTER.action);
        COMMANDS: key = bind(Char(':'),":","commands", Run(Command::Commands));
        CONTROL_K: key = control('k',"ctrl-k","commands",Run(Command::Commands));
        SEARCH: key = bind(Char('/'), "/", "search", Run(Command::Search));
        RETRY: key = bind(Char('r'), "r", "retry", Run(Command::Refresh));
        BACK: key = bind(Esc, "esc", "back", Run(Command::Navigate(Navigation::Back)));
        KEYS: key = bind(Char('?'), "?", "keys", Run(Command::Help));
        QUIT: key = bind(Char('q'), "q", "quit", Run(Command::Quit));
        MORE: key = bind(Char(']'), "]", "load more", Run(Command::More));
        INTERRUPT: key = control('c', "ctrl-c", "exit", Run(Command::Quit));
        ARCHIVED: key = bind(Char('X'), "X", "archived tasks", Run(Command::Navigate(Navigation::Tasks(crate::tui::app::TaskFilter::Archived))));
        BROWSE_NAVIGATION: table = &[
            RETRY, NEXT_TAB, PREVIOUS_TAB, BACK,
            bind(KeyCode::Backspace, "backspace", "back", BACK.action),
        ];
        NAV_TIMELINE: key = bind(Char('3'), "3", "Timeline", Run(Command::Navigate(Navigation::Timeline)));
        NAV_ALL_TASKS: key = bind(Char('4'), "4", "All tasks", Run(Command::Navigate(Navigation::WorkspaceTasks)));
        PICKER: table = &[
            PICKER_OPEN,
            MOVE,
            REGISTER,
            CLOSE,
        ];
        PICKER_OPEN: key = bind(Enter, "enter", "open project", Open);
        HELP: table = &[CLOSE, bind(Down, "↑↓", "scroll", Move(1))];
        UNAVAILABLE: table = &[
            bind(Down, "↑↓", "select", Move(1)),
            bind(Esc, "esc", "back", Escape),
        ];
    },
    "Lists" => {
        pub(super) OPEN: key = bind(Enter, "enter", "open", Open);
        MOVE: key = bind(Down, "↑↓", "move", Move(1));
        MOVEMENT: table = &[
            MOVE,
            bind(Char('g'), "g", "first row", Move(isize::MIN)),
            bind(Char('G'), "G", "last row", Move(isize::MAX)),
            bind(Up, "↑", "move up", Move(-1)),
            bind(Char('j'), "j", "move down", Move(1)),
            bind(Char('k'), "k", "move up", Move(-1)),
            bind(PageDown, "pgdn", "next page", Move(10)),
            bind(PageUp, "pgup", "previous page", Move(-10)),
            bind(Home, "home", "first row", Move(isize::MIN)),
            bind(End, "end", "last row", Move(isize::MAX)),
        ];
        SEGMENT: key = bind(Char('v'), "v", "next segment", Action::Segment(1));
        PREV_SEGMENT: key = bind(Char('V'), "V", "previous segment", Action::Segment(-1));
        NEXT_TAB: key = bind(Tab, "tab", "next tab", Action::Tab(1));
        PREVIOUS_TAB: key = Binding {
            modifiers: KeyModifiers::SHIFT,
            ..bind(BackTab, "shift-tab", "previous tab", Action::Tab(-1))
        };
        LEFT: key = bind(Left, "←", "collapse", Arrow(false));
        FOLD: key = bind(Right, "←→", "fold", Arrow(true));
        LOGS: key = bind(Char('f'), "f", "logs", Run(Command::ToggleLogs));
        pub(super) REOPEN: key = bind(Char('R'), "R", "reopen", Run(Command::Reopen));
        FILTER_EVENTS: key = bind(Char('F'), "F", "filter", Run(Command::Navigate(Navigation::FilterTimeline)));
        pub(super) CLEAR: key = bind(Char('x'), "x", "clear filters", ClearFilter);
        TOGGLE_DETAILS: key = bind(Char('d'), "d", "hide details", ToggleDetails);
        DETAILS: key = bind(Char('i'), "i", "details", Details);
        ANSWER_OR_OPEN: key = bind(Enter, "enter", "answer or open", Open);
        OPEN_TASK: key = bind(Enter, "enter", "open task", Open);
        pub(super) OPEN_FLOW: key = bind(Enter, "enter", "open flow tab", Open);
        TOGGLE: key = bind(Char(' '), "space", "toggle", Arrow(true));
        CHOOSE: key = bind(Char(' '), "space", "choose", ToggleChoice);
        TASK_FILTER: key = bind(Char('f'), "f", "filter", Run(Command::Navigate(Navigation::TaskFilters)));
        SEARCH_INPUT: table = &[
            bind(Enter, "enter", "open", Open),
            bind(Down, "↑↓", "results", Move(1)),
            bind(Tab, "tab", "filters", Action::Tab(1)),
            control('r', "ctrl-r", "reset", ResetSearch),
            FORM_CHANGE,
            CLOSE,
        ];
        CLOSE: key = bind(Esc, "esc", "close", Escape);
    },
    "Tasks" => {
        WORK: table = &[
            NEXT_TAB,
            STATUS,
            WORK_ACTIONS,
            ADD_NOTE,
            EDIT_TASK,
            CLOSE,
            DETAILS,
        ];
        pub(super) WORK_ACTIONS: key = bind(Char('a'), "a", "actions", Actions);
        ADD_NOTE: key = bind(Char('c'), "c", "add note", Run(Command::Note));
        EDIT_TASK: key = bind(Char('e'), "e", "edit", Menu(TaskAction::Edit));
        ARCHIVE_TASK: key = bind(Char('x'), "x", "archive", Menu(TaskAction::Archive));
        RESTORE_TASK: key = bind(Char('R'), "R", "restore", Menu(TaskAction::Restore));
        WORK_DIRECT: table = &[
            bind(Char('n'), "n", "add a subtask", Menu(TaskAction::Add)),
            bind(Char('l'), "l", "link", Menu(TaskAction::Link)),
            bind(Char('u'), "u", "remove link", Menu(TaskAction::Unlink)),
            ARCHIVE_TASK,
            RESTORE_TASK,
            bind(Char('m'), "m", "move", Menu(TaskAction::Move)),
        ];
        APPEND_LOG: key = bind(Char('L'), "L", "append log", Run(Command::AppendLog));
        MENU: table = &[
            bind(Enter, "enter", "choose", Open),
            MOVE,
            CLOSE,
            ROW_MENU_EDIT,
            bind(Char('n'), "n", "Add a subtask", Menu(TaskAction::Add)),
            bind(Char('l'), "l", "Link to another task", Menu(TaskAction::Link)),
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
        ROW_MENU: table = &[
            ROW_MENU_EDIT,
            bind(Char('s'), "s", "Change status", Menu(TaskAction::Status)),
            bind(Char('c'), "c", "Add note", Menu(TaskAction::Note)),
            bind(Char('L'), "L", "Append root log", Menu(TaskAction::Log)),
        ];
        ROW_MENU_EDIT: key = bind(Char('e'), "e", "Edit fields", Menu(TaskAction::Edit));
        STATUS: key = bind(Char('s'), "s", "status", Run(Command::Status));
        LINKS: key = bind(Char('u'), "u", "remove link", RemoveLink);
        NEW_TASK: key = bind(Char('N'), "N", "new task", Run(Command::Navigate(Navigation::NewProjectTask)));
        pub(super) ARTIFACT_DETAILS: key = bind(Enter, "enter", "details", Open);
        SAVE_FILE: key = bind(Char('s'), "s", "save a copy", Run(Command::SaveCopy));
        OWNER: key = bind(Char('o'), "o", "open", Run(Command::Owner));
        TASK_NAVIGATION: table = &[OPEN, PREVIOUS_TAB, DETAILS, CLEAR, RETRY];
        DECISION: table = &[
            bind(Enter, "enter", "choose", Open),
            MOVE,
            WRITE_ANSWER,
            WHOLE_CONTEXT,
            DECISION_HISTORY,
            DECISION_BACK,
        ];
        pub(super) WRITE_ANSWER: key = bind(Char('w'), "w", "write an answer", Run(Command::Answer));
        WHOLE_CONTEXT: key = bind(Char('+'), "+", "whole context", Run(Command::Context));
        DECISION_HISTORY: key = bind(Char('h'), "h", "history", Run(Command::Navigate(Navigation::History)));
        DECISION_BACK: key = bind(Esc, "esc", "back", Escape);
        FORM: table = &[FORM_SAVE, FORM_NEXT_FIELD, FORM_CHANGE, FORM_CANCEL];
        FORM_SAVE: key = control('s', "ctrl-s", "save", Submit);
        FORM_NEXT_FIELD: key = bind(Tab, "tab", "next field", Action::Tab(1));
        FORM_CHANGE: key = bind(Right, "←→", "change", Arrow(true));
        FORM_CANCEL: key = bind(Esc, "esc", "cancel", Escape);
        FORM_NAVIGATION: table = &[
            PREVIOUS_TAB, RELOAD,
            bind(Down, "↓", "next field", Action::Tab(1)),
            bind(Up, "↑", "previous field", Action::Tab(-1)),
        ];
        RELOAD: key = control('r', "ctrl-r", "reload", Reload);
        EDIT_CONFLICT: table = &[
            control('o', "ctrl-o", "save mine", SaveMine),
            control('r', "ctrl-r", "use saved", UseSaved),
            FORM_CANCEL,
        ];
        STATUS_FORM: table = &[
            bind(Enter, "enter", "change status", Submit),
            bind(Right, "←→", "status", Arrow(true)),
            FORM_NEXT_FIELD, FORM_CANCEL,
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
            WRITTEN_SUBMIT,
            NEWLINE,
            WRITTEN_REASON,
            DECISION_BACK,
        ];
        WRITTEN_SUBMIT: key = control('s', "ctrl-s", "record answer", Submit);
        WRITTEN_REASON: key = bind(Tab, "tab", "reason", Action::Tab(1));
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
    let Some(target) = app.target() else {
        return Vec::new();
    };
    if target.archived() {
        return MENU
            .iter()
            .filter(|binding| binding.action == Menu(TaskAction::Restore) && target.root())
            .map(|&binding| (binding, None))
            .collect();
    }
    if target.decision() {
        let mut actions = vec![(ROW_MENU_EDIT, None)];
        if target.record["resolution"] == "answered" {
            actions.push((
                bind(Char('R'), "R", "Reopen decision", Menu(TaskAction::Reopen)),
                None,
            ));
        } else if target.record["status"] != "closed" {
            actions.push((
                bind(Char('w'), "w", "Write an answer", Menu(TaskAction::Answer)),
                None,
            ));
        }
        return actions;
    }
    ROW_MENU
        .iter()
        .chain(MENU.iter().skip(4))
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
    if app.inspector.is_some() {
        [NEXT_TAB, PREVIOUS_TAB]
    } else {
        [
            Binding {
                label: "next project",
                ..NEXT_TAB
            },
            Binding {
                label: "previous project",
                ..PREVIOUS_TAB
            },
        ]
    }
}

const CLEAR_SHORT_LABEL: &str = "clear";

fn hint(binding: Binding) -> String {
    format!("{} {}", binding.chord, binding.label)
}

/// The reminder under an active timeline filter.
pub(super) fn timeline_filter_hint() -> String {
    format!(
        " {} · {} change · {} {CLEAR_SHORT_LABEL}",
        hint(LOGS),
        FILTER_EVENTS.chord,
        CLEAR.chord
    )
}

/// Positions of the view-bar sections in `BROWSE`.
pub(super) const SECTION_TASKS: usize = 3;
pub(super) const SECTION_FLOWS: usize = 4;
pub(super) const SECTION_FILES: usize = 5;

pub(super) fn sections(app: &App) -> [(&'static str, Command); 6] {
    std::array::from_fn(|i| {
        let entry = BROWSE[i];
        let Run(command) = entry.action else {
            unreachable!("section binding")
        };
        let label = match (app.loc.project.is_some(), i) {
            (true, SECTION_TASKS) => "Tasks",
            (true, SECTION_FLOWS) => "Flows",
            (true, SECTION_FILES) => "Files",
            _ => entry.label,
        };
        (label, command)
    })
}

fn fold_hint(app: &App) -> Option<Binding> {
    if app.arrow_bound(true) {
        Some(FOLD)
    } else if app.arrow_bound(false) {
        Some(Binding {
            label: "parent",
            ..LEFT
        })
    } else {
        None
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
        Layer::Unavailable => return UNAVAILABLE.to_vec(),
        Layer::Form => {
            let Mode::Form(form) = &app.mode else {
                unreachable!("form layer")
            };
            if form.kind == FormKind::Reopen {
                return vec![
                    Binding {
                        label: "reopen",
                        ..FORM_SAVE
                    },
                    FORM_CANCEL,
                ];
            }
            if form.kind == FormKind::Answer {
                match form.focused_kind() {
                    Some(FieldKind::Multiline) => return WRITTEN.to_vec(),
                    Some(FieldKind::Text) => {
                        return vec![WRITTEN_SUBMIT, FORM_NEXT_FIELD, DECISION_BACK];
                    }
                    _ => {}
                }
            }
            use super::form::TaskWrite;
            if form.conflict().is_some() {
                return EDIT_CONFLICT.to_vec();
            }
            let mut bindings = if form.kind == FormKind::Answer {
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
                entries[0].label = form.submit_label;
                if form.kind == FormKind::TimelineFilter && form.choice_focus() {
                    entries[2] = TOGGLE;
                    entries.insert(
                        2,
                        Binding {
                            chord: "↑↓←→",
                            label: "move",
                            ..FORM_CHANGE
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
        Layer::Commands => return vec![OPEN, MOVE, CLOSE],
        Layer::MoveResult => return MOVE_RESULT.to_vec(),
        Layer::Search => {
            let search = app.search.as_ref().expect("search layer");
            let mut entries: Vec<Binding> = SEARCH_INPUT
                .iter()
                .copied()
                .filter(|entry| match entry.action {
                    Open | Move(_) => search.results.len() > 0,
                    Arrow(_) => search.can_change_setting(),
                    _ => true,
                })
                .collect();
            if matches!(
                search.focus,
                super::app::search::Focus::Type
                    | super::app::search::Focus::Status
                    | super::app::search::Focus::Field
            ) {
                let after_tab = entries
                    .iter()
                    .position(|entry| entry.label == "filters")
                    .map_or(entries.len(), |index| index + 1);
                if search.inside_filter {
                    entries.splice(
                        after_tab..after_tab,
                        [
                            Binding {
                                label: "toggle",
                                ..CHOOSE
                            },
                            Binding {
                                label: "value",
                                ..FORM_CHANGE
                            },
                            Binding {
                                label: "clear",
                                ..CLEAR
                            },
                        ],
                    );
                    entries.retain(|entry| entry.action != Arrow(true) || entry.label == "value");
                    if let Some(close) = entries.iter_mut().find(|entry| entry.action == Escape) {
                        close.label = "leave filter";
                    }
                } else {
                    entries.insert(
                        after_tab,
                        Binding {
                            label: "enter a filter",
                            ..CHOOSE
                        },
                    );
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
            TaskTab::Work => std::iter::once(Binding {
                label: "navigate",
                ..MOVE
            })
            .filter(|_| task.actions().next().is_some())
            .chain(work_bindings(app))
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
                vec![MOVE, NEXT_TAB, other, DETAILS, CLOSE]
            }
            TaskTab::Timeline => vec![OPEN, NEXT_TAB, DETAILS, CLOSE],
            TaskTab::Decisions => vec![OPEN, NEXT_TAB, CLOSE],
        };
    }
    match app.loc.view {
        View::Workspace | View::AllTasks(_) | View::AllFlows(_) | View::Projects(_)
            if app.overview.is_some() && app.projects.is_empty() =>
        {
            vec![REGISTER_HERE, QUIT]
        }
        View::Workspace if app.rows.is_empty() => {
            vec![
                Binding {
                    label: "all tasks",
                    ..NAV_ALL_TASKS
                },
                Binding {
                    label: "timeline",
                    ..NAV_TIMELINE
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
            vec![open, next, SEGMENT, PREV_SEGMENT, previous]
        }
        View::Timeline => {
            let mut bindings = if app.rows.is_empty() {
                vec![LOGS, FILTER_EVENTS]
            } else {
                vec![OPEN_TASK, DETAILS, LOGS, FILTER_EVENTS, MOVE]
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
        View::AllFlows(_) => vec![OPEN_FLOW, SEGMENT, MOVE],
        View::ProjectFiles => {
            let mut hints = vec![ARTIFACT_DETAILS, list_tabs(app)[0]];
            if app.selected()["source"] == "stored" {
                hints.push(SAVE_FILE);
            }
            hints
        }
        View::Projects(_) => {
            vec![PICKER_OPEN, REGISTER, SEGMENT]
        }
        View::Decision if app.loc.owner["resolution"] == "answered" => {
            let mut hints = Vec::new();
            if app.loc.owner["historical"] != true
                && app.loc.owner["archived"] != true
                && app.loc.owner["ancestor_historical"] != true
            {
                hints.push(REOPEN);
            }
            if has_decision_context(app) {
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
    if text_focus(app) {
        return false;
    }
    if app.connection_notice().is_some() || app.overview_error.is_some() {
        return true;
    }
    let view_error = app.retryable_view_error();
    let project_error = app
        .focused_project()
        .and_then(|index| app.projects.get(index))
        .or(app.loc.project.as_ref())
        .is_some_and(|project| app.project_error(project).is_some());
    let unreadable_row =
        matches!(app.loc.view, View::Projects(_)) && app.selected()["error"].is_object();
    let browse_error = view_error
        || app.loc.owner["unavailable_notice"].is_string()
        || project_error
        || unreadable_row;
    match app.top_layer() {
        Layer::Browse | Layer::Projects => browse_error || app.preview_failed(),
        Layer::Unavailable => true,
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
        | Layer::Commands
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

fn raw_hints(app: &App, show_discovery: bool, show_details_hint: bool) -> Vec<Binding> {
    let mut entries = local(app);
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
            entries.splice(at..at, [SEARCH, COMMANDS]);
        }
    }
    if app.top_layer() == Layer::Browse
        && !app.projects.is_empty()
        && !app.empty_project()
        && ![REOPEN.action, RESTORE_TASK.action, REGISTER.action]
            .iter()
            .any(|action| entries.iter().any(|binding| binding.action == *action))
    {
        entries.push(REGISTER);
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

pub(super) fn resolve(app: &App, key: KeyEvent) -> Option<Action> {
    let layer = app.top_layer();
    if layer == Layer::Browse
        && app.unavailable_line_selected()
        && key.modifiers.is_empty()
        && matches!(key.code, Enter | Right)
    {
        return Some(Run(Command::Navigate(Navigation::UnavailableProjects)));
    }
    let mut entries = raw_hints(app, false, false);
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
    if matches!(
        layer,
        Layer::Browse | Layer::Task | Layer::Decision | Layer::Detail
    ) {
        entries.extend([CONTROL_K, COMMANDS]);
    }
    match layer {
        Layer::Browse => {
            if app.can_toggle_details() {
                entries.push(TOGGLE_DETAILS);
            }
            entries.retain(|entry| !matches!(entry.action, Arrow(_)));
            entries.extend(BROWSE.iter().copied().filter(|binding| {
                !matches!(app.loc.view, View::AllFlows(_)) || binding.action != Run(Command::More)
            }));
            entries.extend_from_slice(BROWSE_NAVIGATION);
            if app.arrow_bound(false) {
                entries.push(LEFT);
            }
            if app.arrow_bound(true) {
                entries.push(FOLD);
            }
            entries.extend([SEGMENT, PREV_SEGMENT]);
            entries.extend(WORK_DIRECT.iter().copied().filter(|entry| {
                action_items(app)
                    .iter()
                    .any(|(binding, disabled)| binding.action == entry.action && disabled.is_none())
            }));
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
                        .filter(|entry| entry.action != ClearFilter),
                );
                if task.page_entry().is_some() {
                    entries.push(MORE);
                }
                entries.extend(WORK_DIRECT.iter().copied().filter(|entry| {
                    action_items(app).iter().any(|(binding, disabled)| {
                        binding.action == entry.action && disabled.is_none()
                    })
                }));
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
                entries.extend([LEFT, FORM_CHANGE]);
                if form.kind == FormKind::TimelineFilter {
                    entries.push(TOGGLE);
                }
            }
            if form.is_write(super::form::TaskWrite::Status) {
                entries.push(FORM_SAVE);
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
        Layer::Commands => entries.push(bind(Up, "↑", "previous", Move(-1))),
        Layer::Search => {
            entries.push(PREVIOUS_TAB);
            if matches!(
                app.search.as_ref().expect("search").focus,
                super::app::search::Focus::Type
                    | super::app::search::Focus::Status
                    | super::app::search::Focus::Field
            ) {
                entries.push(CLEAR);
                entries.push(CHOOSE);
            }
            entries.push(bind(Up, "↑↓", "results", Move(-1)));
            if !text_focus(app) {
                entries.push(LEFT);
                entries.push(MORE);
                entries.extend_from_slice(MOVEMENT);
            }
        }
        Layer::Review => entries.push(RELOAD),
        Layer::Keys => entries.push(KEYS),
        Layer::Unavailable => {
            entries.push(bind(KeyCode::Backspace, "backspace", "back", Escape));
        }
        Layer::Projects => {
            entries.push(PROJECTS);
            entries.extend_from_slice(&BROWSE[SECTION_TASKS..=SECTION_FILES]);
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
    if matches!(layer, Layer::Task | Layer::Decision | Layer::Detail) {
        entries.extend_from_slice(&BROWSE[..6]);
        entries.extend([PROJECTS, NEW_TASK]);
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
    let find = |key: KeyEvent| {
        entries
            .iter()
            .find(|entry| entry.matches(key))
            .map(|entry| entry.action)
    };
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

/// Footer chords with the arrow that stands for the key: `→/enter`, `←/esc`.
#[cfg(test)]
pub(super) fn hints(app: &App) -> Vec<Binding> {
    hints_for(app, true, true)
}

pub(super) fn hints_for(app: &App, show_discovery: bool, show_details_hint: bool) -> Vec<Binding> {
    let mut entries = raw_hints(app, show_discovery, show_details_hint);
    let arrow = |arrow: KeyCode, key: KeyCode| {
        let (arrow, key) = (
            KeyEvent::new(arrow, KeyModifiers::NONE),
            KeyEvent::new(key, KeyModifiers::NONE),
        );
        let action = resolve(app, key);
        arrow_fallback(app, arrow).is_some() && action.is_some() && resolve(app, arrow) == action
    };
    let (right_opens, left_closes) = (arrow(Right, Enter), arrow(Left, Esc));
    for entry in &mut entries {
        match (entry.key, entry.chord) {
            (Enter, "enter") if right_opens => entry.chord = RIGHT_ENTER_CHORD,
            (Esc, "esc") if left_closes => entry.chord = LEFT_ESC_CHORD,
            _ => {}
        }
    }
    if app.connection_notice().is_some() {
        entries.retain(|entry| !is_write(entry.action));
    }
    entries
}

/// Actions that send a write to the daemon; they stay disabled while it is unreachable.
pub(super) fn is_write(action: Action) -> bool {
    matches!(
        action,
        Menu(_)
            | Actions
            | Run(Command::Note
                | Command::AppendLog
                | Command::Status
                | Command::Answer
                | Command::Reopen
                | Command::Navigate(Navigation::NewProjectTask | Navigation::Register))
    )
}

const RIGHT_ENTER_CHORD: &str = "→/enter";
const LEFT_ESC_CHORD: &str = "←/esc";

type HelpEntry = (&'static str, &'static str);

pub(super) const KEYS_HELP: &[(&str, &[HelpEntry])] = &[
    (
        "Views",
        &[
            ("1 2 3", "needs you, decisions, timeline"),
            ("4 5 6", "tasks, flows, projects or files"),
            ("p P", "all projects / picker"),
            ("tab", "next project scope"),
            ("/", "search"),
            (": ctrl-k", "commands"),
            ("esc", "back"),
            ("← →", "back / open where unused"),
            ("q", "quit"),
        ],
    ),
    (
        "Lists",
        &[
            ("↑↓ j k g G", "move / first / last"),
            ("enter", "open or answer"),
            ("r esc", "Unavailable: retry one / back"),
            ("←→", "tasks: fold, parent, child"),
            ("tab", "next inspector tab"),
            ("shift-tab", "reverse Tab"),
            ("v V", "next / previous segment"),
            ("f", "task filter / timeline logs"),
            ("F", "timeline filters"),
            ("i", "details"),
            ("d", "hide/show details pane"),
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
            ("l", "link (actions)"),
            ("m", "move"),
        ],
    ),
    (
        "More",
        &[
            ("t A", "project tasks, files"),
            ("R", "register, reopen or restore"),
            ("]", "load more"),
            ("x", "clear filter, archive"),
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
            ("ctrl-r", "reload or reset search"),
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
