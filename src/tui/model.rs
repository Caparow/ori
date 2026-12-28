use super::command::{DecisionFilter, ProjectSegment, TaskFilter};
use serde_json::Value;
pub(in crate::tui) const CHOOSE_PROJECT_FIRST: &str = "Choose a project first";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum NeedsQuery {
    Decisions,
    Blocked,
    Waiting,
    InProgress,
}

impl NeedsQuery {
    pub(in crate::tui) fn index(self) -> usize {
        NEEDS_SECTIONS
            .iter()
            .position(|section| section.query == self)
            .expect("Needs you section")
    }
}

#[derive(Clone, Copy)]
pub(in crate::tui) struct NeedsSection {
    pub query: NeedsQuery,
    pub key: &'static str,
    pub queue: &'static str,
    pub heading: &'static str,
    pub count: Option<&'static str>,
}

pub(in crate::tui) const NEEDS_SECTIONS: [NeedsSection; 4] = [
    NeedsSection {
        query: NeedsQuery::Decisions,
        key: "decisions_open",
        queue: "decisions_open",
        heading: "Decisions",
        count: Some("open_decisions"),
    },
    NeedsSection {
        query: NeedsQuery::Blocked,
        key: "blocked",
        queue: "blocked",
        heading: "Blocked",
        count: Some("blocked"),
    },
    NeedsSection {
        query: NeedsQuery::Waiting,
        key: "waiting",
        queue: "waiting",
        heading: "Waiting on a reply",
        count: Some("waiting_flows"),
    },
    NeedsSection {
        query: NeedsQuery::InProgress,
        key: "in_progress_roots",
        queue: "in_progress",
        heading: "In progress",
        count: None,
    },
];

pub(in crate::tui) fn search_file(hit: &Value) -> Option<&Value> {
    hit["source"].is_string().then(|| &hit["artifact"])
}

pub(in crate::tui) fn event_author(event: &Value) -> &Value {
    if event["type"] == "note" && !event["note"]["author"].is_null() {
        &event["note"]["author"]
    } else {
        &event["author"]
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tui) enum TaskList {
    Children,
    OpenDecisions,
    Decisions,
    Files,
    Log,
    Notes,
    FlowEvents,
    Timeline,
    Links,
    History,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tui) enum TaskTab {
    Work,
    Decisions,
    Files,
    Log,
    Flow,
    Timeline,
}

impl TaskTab {
    pub(in crate::tui) fn for_record(self, record: &Value, flow: &Value) -> Self {
        match self {
            Self::Log if !record["parent"].is_null() => Self::Work,
            Self::Flow if flow["state"] == "absent" => Self::Work,
            _ => self,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Work => "Work",
            Self::Decisions => "Decisions",
            Self::Files => "Files",
            Self::Log => "Log",
            Self::Flow => "Flow",
            Self::Timeline => "Timeline",
        }
    }

    pub(in crate::tui) fn list(self) -> TaskList {
        match self {
            Self::Work => TaskList::OpenDecisions,
            Self::Decisions => TaskList::Decisions,
            Self::Files => TaskList::Files,
            Self::Log => TaskList::Log,
            Self::Flow => TaskList::FlowEvents,
            Self::Timeline => TaskList::Timeline,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum FlowSegment {
    Active,
    Waiting,
    Running,
    Paused,
    Closed,
    All,
}

impl FlowSegment {
    pub const ALL: [Self; 6] = [
        Self::Active,
        Self::Waiting,
        Self::Running,
        Self::Paused,
        Self::Closed,
        Self::All,
    ];

    pub fn count(self, data: &Value) -> u64 {
        data["flow_states"]
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(key, _)| match self {
                Self::Active => key.as_str() != "closed",
                Self::All => true,
                _ => key.eq_ignore_ascii_case(self.label()),
            })
            .filter_map(|(_, value)| value.as_u64())
            .sum()
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Active => "Active",
            Self::Waiting => "Waiting",
            Self::Running => "Running",
            Self::Paused => "Paused",
            Self::Closed => "Closed",
            Self::All => "All",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::tui) enum TaskWrite {
    Edit,
    Status,
    Add,
    Move,
    Archive,
    Restore,
    Link,
    Note,
}

impl TaskWrite {
    pub(in crate::tui) fn operation(self) -> &'static str {
        match self {
            Self::Edit | Self::Status => "task_update",
            Self::Add => "task_add",
            Self::Move => "task_move",
            Self::Archive => "task_archive",
            Self::Restore => "task_reopen",
            Self::Link => "task_link",
            Self::Note => "task_note",
        }
    }
}

pub(in crate::tui) const LINK_TYPES: [(&str, &str, bool); 5] = [
    ("Blocks", "block", false),
    ("Blocked by", "block", true),
    ("Duplicates", "duplicate", false),
    ("Duplicated by", "duplicate", true),
    ("Relates to", "relate", false),
];

pub(in crate::tui) fn severity_label(severity: &str) -> String {
    let mut chars = severity.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

pub(in crate::tui) fn link_relation<'a>(edge: &'a Value, owner: &Value) -> &'a str {
    let relation = edge["relation"].as_str().expect("link relation");
    let incoming = edge["target"] == *owner;
    LINK_TYPES
        .iter()
        .find(|(_, kind, reversed)| {
            *kind == relation && (relation == "relate" || *reversed == incoming)
        })
        .map_or(relation, |(label, _, _)| *label)
}

pub(in crate::tui) fn link_text(link: &Value, owner: &Value) -> String {
    let peer = link["peer"]["id"].as_str().expect("link peer");
    format!("{} {peer}", link_relation(&link["edge"], owner))
}

#[derive(Clone, PartialEq, Eq)]
pub(in crate::tui) enum View {
    Workspace,
    Tree(TaskFilter),
    Timeline,
    File,
    AllTasks(TaskFilter),
    AllFlows(FlowSegment),
    ProjectFiles,
    Inbox(DecisionFilter),
    Decision,
    Projects(ProjectSegment),
    Task,
    History,
    HistoryEvent,
}
