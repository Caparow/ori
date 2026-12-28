pub(super) mod hints;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Command {
    Navigate(Navigation),
    Search,
    Commands,
    Theme,
    Refresh,
    Help,
    Quit,
    More,
    Note,
    AppendLog,
    Status,
    SaveCopy,
    Owner,
    Answer,
    Reopen,
    ToggleLogs,
    ToggleDetails,
    Context,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Navigation {
    NeedsYou,
    WorkspaceDecisions,
    FilesOrProjects,
    WorkspaceTasks,
    WorkspaceFlows,
    Projects(ProjectSegment),
    Register,
    Back,
    UnavailableProjects,

    FilterTimeline,
    TaskFilters,
    NewProjectTask,
    History,
    Tasks(TaskFilter),
    Decisions(DecisionFilter),
    Timeline,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum TaskFilter {
    #[default]
    Current,
    All,
    Archived,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DecisionFilter {
    Open,
    Answered,
    All,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ProjectSegment {
    Active,
    Registered,
}

/// Positions of the view-bar sections in `BROWSE`.
pub(super) const SECTION_TASKS: usize = 3;
pub(super) const SECTION_FLOWS: usize = 4;
pub(super) const SECTION_FILES: usize = 5;

pub(super) const SECTIONS: [(&str, &str, Command); 6] = [
    (
        "Needs you",
        "Needs you",
        Command::Navigate(Navigation::NeedsYou),
    ),
    (
        "Decisions",
        "Decisions",
        Command::Navigate(Navigation::WorkspaceDecisions),
    ),
    (
        "Timeline",
        "Timeline",
        Command::Navigate(Navigation::Timeline),
    ),
    (
        "All tasks",
        "Tasks",
        Command::Navigate(Navigation::WorkspaceTasks),
    ),
    (
        "All flows",
        "Flows",
        Command::Navigate(Navigation::WorkspaceFlows),
    ),
    (
        "All projects",
        "Files",
        Command::Navigate(Navigation::FilesOrProjects),
    ),
];

impl Command {
    pub(super) fn is_write(self) -> bool {
        matches!(
            self,
            Self::Note
                | Self::AppendLog
                | Self::Status
                | Self::Answer
                | Self::Reopen
                | Self::Navigate(Navigation::NewProjectTask | Navigation::Register)
        )
    }
}
