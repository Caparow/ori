use super::{fields::*, *};

macro_rules! operations {
    ($(($group:ident $($part:ident)*, $handler:ident, $effect:ident, $result:ident, $description:literal, [$($field:expr),*])),+,) => {
        pub(crate) static OPERATIONS: &[Operation] = &[$(Operation {
            name: concat!(stringify!($group) $(,"_",stringify!($part))*),
            path: &[stringify!($group) $(, stringify!($part))*],
            description: $description, fields: &[$($field),*],
            handler: Handler::$handler, effect: Effect::$effect, result: Output::$result,
        }),+];
    };
}

operations! {
    (project add, Register, Registration, Project, "Register a project directory.", [
        PROJECT.form(Form::Positional), PROJECT_KEY.optional()
    ]),
    (project remove, Unregister, Mutation, RemovedProject, "Unregister an exact project root without deleting its files.", [
        PROJECT.form(Form::Positional)
    ]),
    (project resolve, Resolve, Read, Resolution, "Find the nearest registered project or unregistered ledger.", [DIRECTORY.form(Form::Positional)]),
    (project list, Projects, Read, Projects, "List registered projects.", []),
    (project status, Status, Read, Dashboard, "Read counts and work needing attention.", [
        PROJECT.form(Form::Positional).optional(), ALL.optional(), PRIORITIES.optional(),
        STATUS_LIMIT.optional(), CURSOR.optional()
    ]),
    (recap, Recap, Read, Timeline, "Owner events except imports, plus key agent events, newest first. Call first when starting or resuming work or after a context compaction. Omit event for all of them; supply exact types to narrow.", [
        PROJECT.form(Form::Positional).optional(), ALL.optional(), TASK.optional(),
        DESCENDANTS.optional(), EVENTS.filter(), SINCE.optional(), UNTIL.optional(),
        DASH_LIMIT.optional(), CURSOR.optional()
    ]),
    (timeline, Timeline, Read, Timeline, "Latest events, newest first. Omit event and groups for all except logs.", [
        PROJECT.form(Form::Positional).optional(), ALL.optional(), TASK.optional(), GROUPS.form(Form::Repeat).optional(),
        DESCENDANTS.optional(), EVENTS.filter(), SINCE.optional(), UNTIL.optional(),
        DASH_LIMIT.optional(), CURSOR.optional()
    ]),
    (task add, Work, Mutation, Item, "Create a task or decision.", [
        LENS.optional(), VERDICT.optional(), REVIEWED.optional(),
        PROJECT, TYPE, TITLE, DESC.optional(), PARENT.optional(), TAGS.form(Form::Repeat).optional(),
        OPTIONS.form(Form::Repeat).optional(), STATUS.optional(), NEXT.optional(),
        ASSIGNEE.optional(), ACCEPTANCE.optional(), POSITION.optional(), WORKING.optional(),
        PR.optional(), SEVERITY.optional(), FINDING.optional(), EVIDENCE.optional(),
        AFFECTED.optional(), BLOCKING.optional(), DISPOSITION.optional(), ARTIFACT.optional(),
        ARTIFACT_OWNER.optional(), ARTIFACT_REV.optional(), AUTHOR.form(Form::AuthorFlags),
        REQUEST.optional()
    ]),
    (task show, Work, Read, Detail, "Read a task and its field continuations.", [
        PROJECT, TASK.form(Form::Positional)
    ]),
    (task context, Work, Read, TaskContext, "Read task and flow revisions, decisions, blockers, findings, open passes and evidence in one snapshot. Use history_cursor with task_history and next_cursor here.", [
        PROJECT, TASK.form(Form::Positional), CONTEXT_LIMIT.optional(), CURSOR.optional()
    ]),
    (task list, Tasks, Read, Items, "List matching tasks in tree order.", [
        PROJECT.optional(), ALL.optional(), PROJECT_ORDER.form(Form::Repeat).optional(), PARENT.optional(), ROOT.optional(), TASK.optional(),
        TYPE.optional(), STATUS.optional(), LIST_TEXT.optional(), LIST_WORDS.optional(), LIST_TITLE.optional(), LIST_DESC.optional(),
        VIEW.optional(), TAG_FILTER.filter(), ATTENTION.optional(), FLOW_STATE.optional(), CHILDREN.optional(),
        ACTIVE.optional(), UNASSIGNED.optional(), BLOCKING.optional(), TREE_CONTEXT.optional(), EXCLUDE_DECISIONS.optional(),
        INCLUDE_STATUS_HISTORY.optional(), TASK_LIMIT.optional(), CURSOR.optional()
    ]),
    (task projects, TaskProjects, Read, Projects, "Find projects containing an exact task ID.", [
        PROJECT.optional(), ALL.optional(), TASK.form(Form::Positional)
    ]),
    (task tags, TaskTags, Read, Tags, "Count task tags, most common first.", [
        PROJECT.optional(), ALL.optional(), TAG_VIEW.optional(), TAG_ACTIVE_ONLY.optional(),
        ARCHIVED.optional(), TAG_EXCLUDE_DECISIONS.optional()
    ]),
    (task decisions, Decisions, Read, Items, "List open or answered decision previews.", [
        PROJECT.optional(), ALL.optional(), TASK.form(Form::Positional).optional(),
        DECISION_STATE.form(Form::EnumFlags).optional(), TEXT.optional(), DIRECT.optional(),
        INTERLEAVE.optional(), PROJECT_ORDER.form(Form::Repeat).optional(), LIMIT.optional(), CURSOR.optional()
    ]),
    (task update, Work, Mutation, Item, "Change the supplied task fields.", [
        LENS.change(), VERDICT.change(), REVIEWED.change(),
        PROJECT, TASK.form(Form::Positional), STATUS.optional(), REASON.optional(),
        TITLE.optional(), DESC.optional(), OPTIONS.form(Form::Repeat).optional(),
        TAGS.form(Form::Repeat).optional(), ADD_TAGS.filter(), REMOVE_TAGS.filter(),
        ASSIGNEE.optional(), NEXT.optional(), ACCEPTANCE.optional(), POSITION.optional(),
        WORKING.optional(), PR.optional(), SEVERITY.optional(), FINDING.optional(),
        EVIDENCE.optional(), AFFECTED.optional(), BLOCKING.optional(), DISPOSITION.optional(),
        ARTIFACT.optional(), ARTIFACT_OWNER.optional(), ARTIFACT_REV.optional(),
        AUTHOR.form(Form::AuthorFlags), IF_REV.optional(), REQUEST.optional()
    ]),
    (task update_bulk, Work, Mutation, Updated, "Edit tasks atomically. Change status, add or remove tags, set assignee or clear it with null.", [
        PROJECT, TASK_ITEMS.nonempty().form(Form::Repeat), ADD_TAGS.filter(), REMOVE_TAGS.filter(),
        ASSIGNEE.optional(), STATUS.optional(), REASON.optional(), DISPOSITION.optional(),
        AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (task delete, Work, Mutation, Deletion, "Permanently delete tasks, history and owned artifacts. Linked targets are untouched.", [
        PROJECT, TASK_ITEMS.nonempty().form(Form::Repeat), RECURSIVE.optional(), DRY_RUN.optional(),
        SNAPSHOT.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (task note, Work, Mutation, Item, "Append an attributed note.", [
        PROJECT, TASK.form(Form::Positional), TEXT.form(Form::Positional),
        AUTHOR.form(Form::AuthorFlags), IF_REV.optional(), REQUEST.optional()
    ]),
    (task log, Work, Mutation, Log, "Append a top-level task log entry.", [
        PROJECT, TASK.form(Form::Positional), TEXT.form(Form::Positional), EVIDENCE.optional(),
        LENS.optional(), VERDICT.optional(), REVIEWED.optional(),
        WORKING.optional(), ARTIFACT.optional(), ARTIFACT_OWNER.optional(), ARTIFACT_REV.optional(),
        AUTHOR.form(Form::AuthorFlags), IF_REV.optional(), REQUEST.optional()
    ]),
    (task answer, Work, Mutation, Item, "Record a decision answer and its author.", [
        PROJECT, TASK.form(Form::Positional), ANSWER.form(Form::Positional), REASON.optional(),
        AUTHOR.form(Form::AuthorFlags), IF_REV.optional(), REQUEST.optional()
    ]),
    (task history, Work, Read, Events, "Read task history, newest first.", [
        PROJECT, TASK.form(Form::Positional), STATUSES.form(Form::Repeat).optional(),
        TASK_LIMIT.optional(), CURSOR.optional()
    ]),
    (task move, Move, Transfer, Item, "Move a task and its descendants.", [
        PROJECT, TASK.form(Form::Positional), PARENT.optional(), ROOT.optional(),
        TO_PROJECT.optional(), IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (task archive, Work, Mutation, Item, "Archive a task and record its disposition.", [
        PROJECT, TASK.form(Form::Positional), REASON.optional(), ARCHIVE_DISPOSITION.optional(),
        AUTHOR.form(Form::AuthorFlags), IF_REV.optional(), REQUEST.optional()
    ]),
    (task reopen, Work, Mutation, Item, "Restore a task or reopen a decision.", [
        PROJECT, TASK.form(Form::Positional), REASON.optional(), NEXT.optional(),
        AUTHOR.form(Form::AuthorFlags), IF_REV.optional(), REQUEST.optional()
    ]),
    (task link, Work, Mutation, Items, "Link a task to one or more targets.", [
        PROJECT, TASK.form(Form::Positional), RELATION.form(Form::EnumFlags),
        TARGETS.nonempty().form(Form::Rest), IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (task unlink, Work, Mutation, Items, "Remove specified task links.", [
        PROJECT, TASK.form(Form::Positional), RELATION.form(Form::EnumFlags),
        TARGETS.nonempty().form(Form::Rest), IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (task links, Work, Read, Items, "List incoming and outgoing task links.", [
        PROJECT, TASK.form(Form::Positional), LIMIT.optional(), CURSOR.optional()
    ]),
    (task read, TaskRead, Read, TextPage, "Read a pinned field or event. Omit task only for project artifact events.", [
        PROJECT, TASK.form(Form::Positional).optional(), CURSOR, OFFSET.optional(), READ_LIMIT.optional()
    ]),
    (search query, Search, Read, Matches, "Find indexed passages or exact occurrences.", [
        PROJECT.optional(), ALL.optional(), TEXT.form(Form::Positional), TASK.optional(),
        MODE.optional(), ACTIVE_ONLY.optional(), OWNER_ONLY.optional(), TYPE.filter(), STATUS.filter(),
        SEVERITY.filter(), FINDING.filter(), FLOW_STATE.filter(), DECISION_STATES.filter(),
        SOURCE_KINDS.filter(), STORAGE.filter(), SEARCH_FIELD.filter(), TAG_FILTER.filter(), ARCHIVED.filter(),
        BLOCKING.filter(), HISTORY.optional(), ASSIGNEE.filter(), AGENTS.filter(),
        SESSIONS.filter(), ARTIFACT.filter(), SINCE.optional(), UNTIL.optional(), CONTEXT.optional(),
        VERBOSE.optional(), DASH_LIMIT.optional(), CURSOR.optional()
    ]),
    (search read, SearchRead, Read, TextPage, "Read around hit by default or from a byte offset.", [
        PROJECT, HIT.form(Form::Positional), OFFSET.optional(), READ_LIMIT.optional()
    ]),
    (artifact add, ArtifactTransfer, Mutation, Artifact, "Store immutable artifact bytes.", [
        PROJECT, BYTES.optional().form(Form::File), FILE.optional(), TASK.optional(), NAME.optional(), FILENAME.optional(),
        SIZE.optional(), HASH.optional(), IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (artifact upload begin, Artifact, Staging, Upload, "Begin a resumable artifact upload.", [
        PROJECT, NAME, TASK.optional(), FILENAME.optional(), SIZE.optional(), HASH.optional(),
        IF_REV.optional(), REQUEST.optional()
    ]),
    (artifact upload chunk, ArtifactTransfer, Staging, Upload, "Write a verified upload range.", [
        PROJECT, UPLOAD.form(Form::Positional), OFFSET, BYTES.form(Form::File), HASH
    ]),
    (artifact upload status, Artifact, Read, Upload, "Read the acknowledged upload offset.", [
        PROJECT, UPLOAD.form(Form::Positional)
    ]),
    (artifact upload finish, ArtifactTransfer, Mutation, Artifact, "Publish a verified immutable revision.", [
        PROJECT, UPLOAD.form(Form::Positional), HASH, SIZE, AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (artifact link, Artifact, Mutation, Artifact, "Record an external artifact reference.", [
        PROJECT, LOCATION.form(Form::Positional), TASK.optional(), NAME.optional(),
        IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (artifact update, Artifact, Mutation, Updated, "Rename artifacts atomically. Retire old names and preserve their revisions.", [
        PROJECT, FILE_UPDATES.nonempty().form(Form::Repeat), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (artifact list, Artifact, Read, Items, "List artifacts by owner or subtree.", [
        PROJECT, TASK.optional(), DIRECT.optional(), RETIRED.optional(), LIMIT.optional(), CURSOR.optional()
    ]),
    (artifact show, Artifact, Read, Artifact, "Read artifact metadata at a revision.", [
        PROJECT, NAME.form(Form::Positional), TASK.optional(), REVISION.optional(), VERSIONS.optional(),
        LIMIT.optional(), CURSOR.optional()
    ]),
    (artifact read, Artifact, Read, Bytes, "Read a verified range of stored bytes.", [
        PROJECT, NAME.form(Form::Positional), TASK.optional(), OFFSET.optional(), LENGTH.optional(),
        REVISION.optional()
    ]),
    (artifact delete, Artifact, Mutation, Deletion, "Permanently delete current or retired names and their revisions, or only older versions. Linked targets are untouched.", [
        PROJECT, FILE_ITEMS.nonempty().form(Form::Repeat), KEEP_CURRENT.optional(), DRY_RUN.optional(),
        SNAPSHOT.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (artifact remove, Artifact, Mutation, Artifact, "Retire an artifact name and retain its revisions.", [
        PROJECT, NAME.form(Form::Positional), TASK.optional(), IF_REV, AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow list, Flows, Read, Items, "List matching flows.", [
        PROJECT.optional(), ALL.optional(), FLOW_FILTER.optional(), FLOW_ATTENTION.optional(), LIMIT.optional(),
        CURSOR.optional()
    ]),
    (flow status, Flow, Read, Flow, "Read the flow and budget. Use task_read for continued fields.", [
        PROJECT, TASK.form(Form::Positional)
    ]),
    (flow start, Flow, Mutation, Flow, "Start a flow.", [
        PROJECT, TASK.form(Form::Positional), IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow start_pass, Flow, Mutation, PassTransition, "Atomically start an absent root flow, adopt its budget and reserve the first pass. Retry with the same request_key and arguments.", [
        PROJECT, TASK.form(Form::Positional), USED, CAP.optional(), DEADLINE.optional(), PASS_KEY, ASSIGNMENT,
        IF_FLOW_REV.optional(), IF_BUDGET_REV.optional(), IF_TASK_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow pause, Flow, Mutation, Flow, "Pause a flow and retain its handoff.", [
        PROJECT, TASK.form(Form::Positional), CHECKPOINT.optional(), NEXT.optional(),
        IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow await, Flow, Mutation, Flow, "Wait for a decision or external event.", [
        PROJECT, TASK.form(Form::Positional), REASON, WAIT_KEY.optional(), CHECKPOINT.optional(),
        NEXT.optional(), IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow resume, Flow, Mutation, Flow, "Resume a paused or waiting flow.", [
        PROJECT, TASK.form(Form::Positional), FLOW_ANSWER.optional(), WAIT_KEY.optional(),
        IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow close, Flow, Mutation, Flow, "Close a flow with its outcome.", [
        PROJECT, TASK.form(Form::Positional), OUTCOME, IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow budget adopt, Flow, Mutation, Flow, "Adopt the root task budget once. Retry with identical terms.", [
        PROJECT, TASK.form(Form::Positional), USED, CAP.optional(), DEADLINE.optional(),
        IF_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow pass reserve, Flow, Mutation, Flow, "Reserve a pass in the task budget.", [
        PROJECT, TASK.form(Form::Positional), PASS_KEY, ASSIGNMENT, IF_REV.optional(),
        IF_FLOW_START_EVENT.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow pass finish, Flow, Mutation, Flow, "Finish a reserved pass.", [
        PROJECT, TASK.form(Form::Positional), PASS_KEY, OUTCOME, NOTE.optional(), NEXT.optional(),
        IF_TASK_REV.optional(), IF_REV.optional(), IF_FLOW_START_EVENT.optional(),
        AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow pass advance, Flow, Mutation, PassTransition, "Finish an open pass and reserve next_key on the same task atomically. If reservation fails the source stays open. Retry with the same request_key and arguments.", [
        PROJECT, TASK.form(Form::Positional), PASS_KEY, OUTCOME, NOTE.optional(), NEXT.optional(), NEXT_KEY, ASSIGNMENT,
        IF_FLOW_REV.optional(), IF_BUDGET_REV.optional(), IF_TASK_REV.optional(), AUTHOR.form(Form::AuthorFlags), REQUEST.optional()
    ]),
    (flow pass assert_idle, Flow, Read, Flow, "Check for outstanding subtree passes.", [
        PROJECT, TASK.form(Form::Positional)
    ]),
}
