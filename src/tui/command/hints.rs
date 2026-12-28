use crossterm::event::{KeyCode, KeyModifiers};

#[derive(Clone, Copy)]
pub(in crate::tui) struct Hint {
    pub id: HintId,
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
    pub key: &'static str,
    pub short_key: &'static str,
    pub label: &'static str,
    pub short_label: &'static str,
    pub tier: u8,
    pub group: &'static str,
    pub help_key: &'static str,
    pub help: &'static str,
}

// A range displays the whole set of directions. Each binding dispatches
// one direction, with separate actions for the others.
macro_rules! chord {
    ((Ctrl $c:literal)) => {
        (
            KeyCode::Char($c.to_ascii_lowercase()),
            KeyModifiers::CONTROL,
            concat!("Ctrl+", $c),
        )
    };
    ($c:literal) => {
        (KeyCode::Char($c), KeyModifiers::NONE, concat!($c))
    };
    ((Alt Enter)) => {
        (KeyCode::Enter, KeyModifiers::ALT, "Alt+Enter")
    };
    ((Shift Enter)) => {
        (KeyCode::Enter, KeyModifiers::SHIFT, "Shift+Enter")
    };
    (BackTab) => {
        (KeyCode::BackTab, KeyModifiers::SHIFT, "Shift+Tab")
    };
    (Backspace) => {
        (KeyCode::Backspace, KeyModifiers::NONE, "Bksp")
    };
    (Up) => {
        (KeyCode::Up, KeyModifiers::NONE, "↑")
    };
    (Down) => {
        (KeyCode::Down, KeyModifiers::NONE, "↓")
    };
    (PageDown) => {
        (KeyCode::PageDown, KeyModifiers::NONE, "PgDn")
    };
    (PageUp) => {
        (KeyCode::PageUp, KeyModifiers::NONE, "PgUp")
    };
    (Space) => {
        (KeyCode::Char(' '), KeyModifiers::NONE, "Space")
    };
    (Left) => {
        (KeyCode::Left, KeyModifiers::NONE, "←")
    };
    (Horizontal) => {
        (KeyCode::Right, KeyModifiers::NONE, "←→")
    };
    ((Vertical $dir:ident)) => {
        (KeyCode::$dir, KeyModifiers::NONE, "↑↓")
    };
    (Arrows) => {
        (KeyCode::Right, KeyModifiers::NONE, "↑↓←→")
    };
    (Pages) => {
        (KeyCode::PageDown, KeyModifiers::NONE, "PgUp/PgDn")
    };
    ($key:ident) => {
        (KeyCode::$key, KeyModifiers::NONE, stringify!($key))
    };
}

pub(in crate::tui) use chord;

macro_rules! hints {
    ($( $id:ident, $key:tt $([$prefix:literal])?, $label:literal, $short_label:literal, $tier:literal, $group:literal, $help:literal; )*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub(in crate::tui) enum HintId { $($id,)* }

        pub(in crate::tui) const HINTS: &[Hint] = &[$({
            let (code, modifiers, text) = chord!($key);
            Hint {
                id: HintId::$id,
                code,
                modifiers,
                key: hints!(@full $key, text $(, $prefix)?),
                short_key: text,
                label: $label,
                short_label: $short_label,
                tier: $tier,
                group: $group,
                help_key: text,
                help: $help,
            }
        },)*];
    };
    (@full $key:tt, $text:ident) => { $text };
    (@full $key:ident, $text:ident, $prefix:literal) => { concat!($prefix, stringify!($key)) };
}
hints! {
    Submit, (Ctrl 'S'), "save", "save", 5, "Forms", "save, record, apply or review";
    Open, Enter ["→/"], "open", "open", 5, "Lists", "open";
    Enter, Enter, "open", "open", 5, "Forms", "new line (multiline) / next field";
    RegisterHere, 'R', "register this directory", "register", 5, "Views", "";
    SaveMine, (Ctrl 'O'), "save mine", "save mine", 4, "Forms", "save mine over the saved version";
    UseSaved, (Ctrl 'R'), "use saved", "use saved", 4, "Forms", "use saved, reload or reset";
    Reload, (Ctrl 'R'), "reload", "reload", 4, "Forms", "";
    Reset, (Ctrl 'R'), "reset", "reset", 4, "Forms", "";
    More, ']', "load more", "load more", 4, "Lists", "load the next page";
    Answer, 'w', "write answer", "write answer", 4, "Tasks", "write an answer";
    Reopen, 'R', "reopen", "reopen", 4, "Tasks", "reopen a decision or restore a branch";
    Restore, 'R', "restore", "restore", 4, "Tasks", "";
    Retry, 'r', "retry", "retry", 4, "Global", "retry a failed read";
    AllTasks, '4', "all tasks", "all tasks", 4, "Views", "";
    Timeline, '3', "timeline", "timeline", 4, "Views", "";
    Register, 'R', "register", "register", 2, "Views", "register a project (Projects, picker, or none registered)";
    Fold, Horizontal, "fold", "fold", 2, "Lists", "fold or unfold; elsewhere back / open";
    Parent, Left, "parent", "parent", 2, "Lists", "";
    NextTab, Tab, "next tab", "next tab", 2, "Lists", "next part of an open task";
    NextField, Tab, "next field", "next field", 2, "Forms", "next field";
    Filters, Tab, "filters", "filters", 2, "Forms", "";
    Change, Horizontal, "change", "change", 2, "Forms", "move the caret or change a choice";
    Grid, Arrows, "move", "move", 2, "Forms", "";
    Toggle, Space, "toggle", "toggle", 2, "Forms", "toggle";
    EnterFilter, Space, "enter a filter", "filter", 2, "Forms", "";
    Newline, Enter, "new line", "new line", 2, "Forms", "";
    ClearOne, 'x', "clear", "clear", 2, "Forms", "clear one filter";
    SaveCopy, 's', "save copy", "save copy", 2, "Tasks", "";
    Owner, 'o', "open", "open", 2, "Tasks", "open the owning task or budget root";
    Unlink, 'u', "remove link", "remove link", 2, "Tasks", "remove a link";
    Log, 'L', "append log", "append log", 2, "Tasks", "append a root log";
    Context, '+', "whole context", "whole context", 2, "Tasks", "whole context";
    History, 'h', "history", "history", 2, "Tasks", "decision history";
    Status, 's', "status", "status", 0, "Tasks", "change status, or save a stored file";
    Actions, 'a', "actions", "actions", 3, "Tasks", "actions";
    Filter, 'f', "filter", "filter", 2, "Lists", "filters";
    Logs, 'L', "logs", "logs", 2, "Lists", "show or hide logs (Timeline)";
    Clear, 'X', "clear filters", "clear", 2, "Lists", "clear filters";
    Info, 'i', "info", "info", 2, "Lists", "technical details: event ID, UTC time, error code";
    Edit, 'e', "edit", "edit", 0, "Tasks", "edit fields";
    Note, 'c', "add note", "add note", 0, "Tasks", "add a note";
    New, 'N', "new task", "new task", 0, "Tasks", "new task";
    Projects, 'p', "projects", "projects", 0, "Views", "all projects";
    Segment, 'v', "segment", "segment", 0, "Lists", "next segment";
    Move, (Vertical Down), "move", "move", 1, "Lists", "move";
    Scroll, Pages, "scroll", "scroll", 1, "Lists", "";
    Details, 'd', "hide details", "details", 1, "Lists", "hide or show details";
    Search, '/', "search", "search", 3, "Views", "search";
    Commands, ':', "commands", "commands", 3, "Views", "commands";
    Quit, 'q', "quit", "quit", 4, "Global", "quit";
    BackEsc, Esc ["←/"], "back", "back", 5, "Global", "back";
    LeaveEsc, Esc, "cancel", "cancel", 5, "Forms", "cancel";
    Keys, '?', "keys", "keys", 5, "Global", "this list";

}
impl HintId {
    pub fn chord(self) -> &'static str {
        self.spec().help_key
    }

    pub fn spec(self) -> &'static Hint {
        let spec = &HINTS[self as usize];
        debug_assert_eq!(spec.id, self);
        debug_assert!(
            spec.tier <= 5
                && !spec.key.is_empty()
                && !spec.short_label.is_empty()
                && !spec.short_key.is_empty()
                && !spec.label.is_empty()
        );
        spec
    }
}
