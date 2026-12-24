# Ori interface design book

Ori keeps a ledger of work for each project: tasks, decisions, files, flows and a timeline of events. Agents write most of it. The owner reads it to pick up work that agents may have continued in their absence. Three interfaces show the same ledger: the **web portal** in a browser, the **terminal interface (TUI)** started with `ori tui`, and the **Pi workbench**, which opens inside the Pi coding agent.

The three interfaces are not identical. Each platform is different, and each interface has traits of its own. They share one set of concepts, functions and navigation rules, so a person who knows one can use the others.

## How to use this book

- **Principles** explain what the interfaces are for.
- **Shared rules** (S-numbers) hold in every interface.
- **Web** (W-numbers), **Terminal** (T-numbers) and **Pi workbench** (P-numbers) state the rules of one interface each. Each such rule names the property of the platform that it follows from.
- To validate an interface, take the shared rules and that interface's own rules one by one. Each rule can be decided as pass or fail by looking at that interface.
- When a rule and an interface disagree, the interface has a defect. When a question has no rule, add the rule here first.

Use the [interactive mock](mock.html) to see the web and terminal layouts, and the [component specification](mock-spec.md) for measurements. The mock's interface switch and state simulator are design tools and are not part of any interface.

## Principles

### Start with the work that needs a person

A useful first screen answers three questions. **What needs my attention? What changed? Where can I act?** A useful detail view gives enough evidence to make that choice and a way back to the same place.

Give each item in the queue a reason to be there: the question and options for a decision, the recorded reason for a block, the requested reply for a waiting flow. An empty queue means the owner can leave. A project that cannot be read means some work may be missing, so the interface says which project and never presents an unknown total as zero.

### Keep the project in view

The project directory and the task ID identify a record together. Two projects can use the same prefix and number. Carry the directory through search, inspection and every write.

| Question | Starting point | What should remain visible |
| --- | --- | --- |
| Which choice is outstanding? | Decisions | Question, parent, author and available answers |
| How does this fit into the work? | Tasks | Ancestors, branch state and direct child progress |
| What changed while I was away? | Timeline | Actor, action, local time and the affected record |
| Why has the agent stopped? | Flows | Wait reason, key, latest checkpoint and next step |
| Which evidence did the agent use? | Files | Owning task or project, storage kind and revision |

Keep the difference between **finding** and **doing** visible. Search looks inside ledger content. Commands jump to a destination or start an action. Contextual actions belong to the selected record.

### Make numbers explainable

Every number on screen has one definition, given in the shared rules, and the same definition in every interface. Collapsing a branch, filtering a list or loading another page never changes a count that describes the ledger.

### Use visual emphasis sparingly

Read the title first: reserve the longest line for the question, title or reason, and align IDs, times, revisions and status words in predictable columns. Pair every colour with a glyph or a word, and never rely on hue alone. Layer surfaces instead of drawing more lines. Give text room before adding columns.

## Shared rules

### Concepts and words

- **S1 Views.** There are six views, in this order and with these names: Needs you, Decisions, Timeline, All tasks, All flows, All projects. Search is not a numbered view.
- **S2 Views of one project.** When one project is in scope, All tasks reads Tasks and All flows reads Flows. Each project also has a Files view (S45).
- **S3 Record identity.** A record is named by its project and its task ID together. Every row outside a single-project scope shows a project label or sits under a project heading.
- **S4 Project label.** A project's label is the shortest suffix of its path that no other registered project shares, for example `x/beacon` and `y/beacon`.
- **S5 Task types.** The types are Task, Milestone, Pull request, Subtask, Defect, Backlog item and Decision, with these words.
- **S6 Task statuses.** The statuses are Planned, In progress, Blocked, Paused and Closed, each shown by its word. Each also has one glyph, the same in every interface: `○` Planned, `◐` In progress, `■` Blocked, `◇` Paused, `✓` Closed. A closed task that was rejected is shown as `✕` Rejected. Where space is tight, the glyph in square brackets stands for the word (`[◐]`); a chip shows glyph and word (W5). The status filter (S37) lists the five statuses. A decision shows `?` Open or `✓` Answered.
- **S7 Flow states.** A flow state has a glyph and a word: `◐` Waiting, `◇` Paused, `✓` Closed, and Running, whose glyph turns through `◐ ◓ ◑ ◒` (S8a) and rests as `●`. A task with no flow shows `◌`.
- **S8 Status and flow are separate.** A task can be In progress while its flow is Waiting. A row that shows both keeps both legible. On a task row the flow state is one mark between the ID and the title on every row: `◌` for no flow, the S7 glyph in its colour for a flow. The word and the wait key show on demand: on the web on hover, focus or tap (W6), in the terminal in the preview of the selected row (T6), in Pi in the reader (P6). Rows that are about flows, the Flows views and the Waiting group of Needs you, keep the glyph, the word and the wait key.
- **S8a Animation.** In the terminal interfaces a state that is stopped and needs someone glows, and the one live state spins; resting and ended states do not move. Waiting, Blocked and Paused go between a dim and a bright form of the state's colour; at normal width the word of a glowing status glows with it, and in tight space so does `[■]` or `[◇]`. Running turns through `◐ ◓ ◑ ◒`. A label of a count, such as the rail totals (`■` Blocked tasks, `◐` Flows waiting, `●` Active flows), is not a state and never moves. Animation can be switched off, and then every state shows its still form, Running as `●`. Where a host cannot redraw on a timer, the still forms show.
- **S9 Wait key.** A waiting flow names what it waits for as `await: <key>`. Detail shows the key in full.
- **S10 Actors.** The owner is shown as "You". An agent is shown by its agent name. (The command line and MCP output say "Owner".)
- **S11 Clock.** A time of day is local and 24-hour, `HH:MM`, whatever the system locale. A view that shows times names the time zone once.
- **S12 Age.** An age reads "just now" under one minute, then "5 min ago", "3 h ago", "2 d ago".
- **S13 Size.** A file size uses decimal steps of 1000 and the units B, KB and MB, with at most one decimal and "." as the separator: "999 B", "1.5 KB", "2.3 MB".
- **S14 Revision.** A revision reads `r12`. The revision on a timeline event is defined in S30a.
- **S15 File hash.** A list shows `sha256:` followed by the first 8 hex digits. Detail shows the full hash.
- **S16 File source line.** Under a file name, the author and the hash or link address stay on one line. The author is never shortened; the hash or address ends in an ellipsis when it does not fit.
- **S17 Severity.** Severity words are capitalised: Low, Medium, High, Critical.
- **S18 Link relations.** The relations are Blocks, Blocked by, Duplicates, Duplicated by and Relates to.
- **S19 Child progress.** A parent shows done/total over its direct children that are not archived and are not decisions. A closed child counts as done, including one closed as rejected. A parent with two direct work items, one closed, shows 1/2.
- **S20 Budget.** A flow's budget reads "3/8 rounds" in a list and "2 of 8 rounds used, 1 in progress" in detail. Without a cap the denominator is left out: "3 rounds". The budget describes consumption, not how close the work is to completion.
- **S21 Attention count.** A project's attention count is the number of rows the project has in the first three sections of Needs you (S23): its open decisions, plus its blocked tasks, plus its other tasks whose flow is waiting. A task counts once, so a blocked task whose flow is waiting counts as blocked only. A project with 11 questions, one block and one wait on a different task shows 13. A count of zero is shown without colour, or left out where the label stands alone, such as a scope tab.
- **S22 Colour roles.** The owner and what waits for the owner are purple; agents are teal; work in progress is blue; finished work and a running flow are green; blocked work is red; paused work is amber. Each interface maps these roles to its own colours.

### What each view contains

- **S23 Needs you.** Needs you has four sections in this order: Decisions, Blocked, Waiting on a reply, In progress. A task is listed once, in the first of these sections that applies to it: an open decision under Decisions, a blocked task under Blocked, a task whose flow is waiting under Waiting on a reply, a top-level task in progress under In progress. A blocked task whose flow is waiting is listed under Blocked only. The total that Needs you shows equals the rows listed in its sections. Decisions is oldest first across all projects, while the Decisions view and project lists follow the order of the project tabs (S26, S47); the two orders are intended. An In progress row names its assignee, or reads `unassigned`; in All Projects the project label stays beside it (S3). A section heading may be set in capitals.
- **S24 Section roles.** Decisions and Waiting on a reply carry the owner's role, Blocked the blocked role, In progress the in-progress role (S22).
- **S25 Calm state.** When the first three sections are empty, the view says "Nothing needs you right now". When a project in scope cannot be read, Needs you names it instead of the calm text.
- **S26 Decisions.** The segments are Open, Answered and All. Open decisions come first, oldest first; answered decisions follow, newest answer first. The first option of a decision that is not yet answered is marked Recommended; once answered, the chosen option is marked Chosen instead. In All Projects decisions are grouped by project, in the order of the project tabs, under a project heading or with a project label on each row (S3).
- **S27 Tasks.** The segments are Open, All and Archived. A tree lists work items; decision tasks are not listed in trees. In All tasks the rows of one project are contiguous, in the order of the project tabs, under a project heading or with a project label on each row (S3).
- **S27a Task filters.** Tasks filters by type, status, flow state and top-level only. While a filter is set, ancestors of matching tasks are shown dimmed for context.
- **S28 Flows.** The segments are Active, Waiting, Running, Paused, Closed and All, and each segment carries its count. Flows are ordered waiting, running, paused, closed, then newest first.
- **S29 Timeline.** Events are listed newest first under day headings. The categories are Status, Notes, Logs, Decisions, Files, Flows and Lifecycle; Logs are off by default. The creation of a decision ("You asked ORI-Q-2") belongs to Decisions; the creation of any other task belongs to Lifecycle. A day heading reads Today, Yesterday, then the local date with its weekday, for example "Tuesday 15 December"; it may be set in capitals.
- **S29a Timeline filters.** The timeline filters by category, by one task in a project scope and by a period. A period is given in local dates or local times; its end is exclusive, and the control says so. Where the filters sit in a sheet, the sheet is titled "Filters", as the other filter sheets are.
- **S30 Timeline sentence.** An event reads as actor, action, record, for example "You asked ORI-Q-2". A file event names the file ("stored report.md on BCN-T-1") and a pass event names the pass ("started pass b on ORI-T-1"). A status change reads with the status words: "changed status from In progress to Blocked on BCN-D-3". A change away from a closed status names how the task was closed: "changed status from Rejected to Planned on BCN-T-4"; an event recorded before the ledger kept how a task was closed reads "from Closed". A row may show the task's title after the sentence.
- **S30a Event details.** The details of an event show the stored fields as the ledger recorded them, including UTC time and status keys; the revision reads as in S14. An event shows the revision of the record it changed: the file's revision for a file event (the removed file's last revision for a removal), the task's revision for every other event.
- **S31 File events.** Where an interface labels a file event, the label is File added, File replaced, File linked or File removed. In a timeline sentence (S30) the verbs are stored, replaced, linked and removed. A timeline row's tag names the category (File, S29) and its sentence carries the verb.
- **S32 Files.** A file row shows the name, the owning task or "Project", whether it is stored or linked, the revision, the age and the size. A linked file has no size; its size cell shows a dash or stays empty.
- **S33 Task detail.** A task's detail has six parts in this order: Work, Decisions, Files, Log, Flow, Timeline. Decisions and Files list the decisions and files of the whole branch, the task and its descendants. Log appears on top-level tasks only, because logs are kept on the top-level task.
- **S34 Detail beside the list.** On a display wide enough for both, the main facts of a record can be read while its list stays in view.

### Search

- **S35 Modes.** The modes are Best match, Exact text, Pattern and Similar meaning.
- **S35a Unavailable mode.** When the daemon cannot search by meaning, choosing Similar meaning shows the daemon's fix and runs no search.
- **S36 Closed and archived.** Search shows closed tasks and hides archived tasks by default. There are three states: closed hidden (archived hidden too), closed shown, archived shown. The header or search summary names the active state, including the default.
- **S37 Filters.** Search filters by type, status and field. Each filter takes several values. When a search has no match, the message names the controls that could widen it: the closed state, then the type, status and field filters.
- **S38 Status and files.** With a status filter set, a file hit is listed only when the task it is attached to has one of the chosen statuses. A file attached to the project is not listed.
- **S39 Status and closed state.** Choosing the status Closed while closed tasks are hidden switches to closed shown. Hiding closed tasks removes Closed from the status filter.
- **S40 Results.** Results are grouped under "Tasks & decisions" and "Stored & linked files", each with its count. A task appears once however many of its fields match. A group with no results is omitted, heading included. The total reads "N matches", where N counts the results listed: one per task and one per file. A section heading may be set in capitals.
- **S41 Archived hit.** A hit on an archived task is marked with the word "Archived".
- **S42 Reset.** One action resets the closed state and the type, status and field filters. The mode is kept.

### Functions

Every interface offers these functions. An interface shows an action only when it applies to the selected record in its current state.

- **S43 Task.** New task, edit fields, change status, add a note, append a log entry, add a subtask, add a link, remove a link, move, archive a branch, restore an archived branch.
- **S43a Archived branches.** Descendants of an archived branch are read-only; Restore is offered on the archived top-level task.
- **S44 Decision.** Choose an option, write an answer, reopen an answered decision.
- **S45 File.** List a project's or a task's files, read a file's detail, save a copy of a stored file. A project's Files view lists the files of the project and of its tasks.
- **S46 Flow.** Read a flow's state, budget, wait and checkpoints, and open its task.
- **S47 Project.** Register project, open a project, retry a project that could not be read. Project lists follow the order of the project tabs.
- **S48 Command palette.** A command palette lists the views, Search, New task, Register project, every project and the active tasks, and filters them as the owner types. The register row at the end of a project list reads "Register project…"; as a command-palette entry, a dialog or form title or a button it reads "Register project" ("+ Register project" on a web button that adds).
- **S49 Changed elsewhere.** When a record changes while the owner edits it, the interface shows the change, keeps the draft and asks for a fresh confirmation. A refresh never submits or replaces a draft.
- **S50 Failure states.** An unreadable project is named, with a retry, while readable projects stay available. In a view over several projects, one unreadable project keeps its banner with its name, cause, fix and retry; two or more collapse to one line, "Unavailable projects: N" followed by their names, and opening the line lists each project with its cause, fix and retry. The list of the view keeps the screen. When the daemon cannot be reached, the interface says so and disables writes. A source the search could not read is counted in the search summary as `Unavailable sources: N`. N counts every source in the searched scope that could not be read, unreadable projects included, whatever the result filters; a filter never changes it. A project is named as unavailable only when it could not be searched. A total that covers several projects keeps the number for the readable projects and adds `Unavailable projects: N`, in the same form, when a project in scope could not be read. This holds for every such total, among them the counts on the Flows segments and the totals of the Projects views.

### Navigation and keys

While a text field has focus, letters belong to the field.

- **S51 View keys.** `1`–`6` open the six views (S1, S2). `/` opens Search. `:` opens the command palette.
- **S52 List keys.** `↑` `↓` or `k` `j` move the selection. Enter opens the selected row.
- **S53 Task keys.** `a` actions, `e` edit fields, `s` change status, `c` add a note, `L` append a log entry, `n` add a subtask, `l` add a link, `u` remove a link, `m` move, `x` archive the branch, `w` write a decision answer, `R` reopen an answered decision or restore an archived branch when one is selected, and register project otherwise where the interface binds it (T17, P16), `N` new task. No task key reuses a list key of S52.
- **S54 Arrows.** Where Left and Right have no other use, Left goes back and Right opens the selected row. Other uses come first: the caret in a text field, the choice in a form field or filter, folding a tree branch. A direction with nothing to do does nothing. Right never confirms a write.
- **S55 Return.** Going back restores the selected row and the filters of the place returned to.
- **S56 First scope.** All Projects is always the first scope. Opening a project from a project list opens that project's Tasks view.

## Web

The browser gives the web portal a pointer, layers, hover, smooth motion and windows from phone width to wide desktop. It also brings its own keyboard conventions.

- **W1 Layout.** A sidebar lists the six views and the registered projects, the main area shows one view, and a top bar holds Search, Commands and the theme control; a wide window has room for all three at once.
- **W2 Scope.** Choosing a project in the sidebar opens its page with the tabs Tasks, Decisions, Timeline and Files, while the numbered views cover all projects. The sidebar stays visible, so scope does not need the view slots.
- **W3 Inspecting.** A task opens in a drawer over the list, which stays partly visible (S34); a browser can draw one layer over another. The drawer has the six parts of S33 as tabs. Esc dismisses the top layer and focus returns to the control that opened it.
- **W4 Selection.** Keyboard focus is shown by an outline, the browser's own mark for the focused control. The task tree also fills its selected row.
- **W5 Status.** A status is a chip with its glyph and word in the status colour. An archived search hit carries a neutral "Archived" chip in the same place (S41).
- **W6 Flow state on a tree row.** Each tree row carries one dot between ID and title: gray for no flow, green for Running, a hollow purple ring for Waiting, amber for Paused, static blue for Closed. Because the browser has hover and focus, the words of S7 and the wait key appear on hover, row focus or a tap. Running pulses; Waiting and Paused glow by opacity, dim and bright; nothing else moves. This is the web's counterpart of the terminal's spin and glow (S8a). Reduced motion keeps every dot still.
- **W7 Tree structure.** One dim dashed guide runs from each expanded parent through its last visible descendant, and only the selected parent's guide is emphasised. Row separators are dimmer than the guides. Lines between rows are a means the browser has.
- **W8 Needs you.** Four cards above the queue give Open decisions, Blocked work, Flows waiting and Active flows, each with its section role on the card edge (S24). The first three cards give the row counts of the Decisions, Blocked and Waiting on a reply sections, so a blocked task whose flow is waiting counts under Blocked work only (S23). A row in the Waiting group shows the wait key (`await: <key>`), and the group heading carries the state word of S7. A rail beside the queue shows recent changes and flow budgets when the window is wide enough.
- **W9 Counts.** Lists state their counts in words: "7 tasks", "3 matching". Child progress is a small meter with done/total. The sidebar counts are the web's own: Needs you shows the attention count of S21, Decisions the open decisions, All tasks the open top-level tasks, All flows the flows that are not closed, and All projects the registered projects.
- **W10 Search.** Search is a dialog over the page. The three closed states are three buttons, Hide closed, Show closed and Show archived, with the active one pressed. A Clear control in the filter row, shown while any filter or the closed state differs from the default, resets them (S42); Ctrl+R reloads a browser page, so it cannot be the reset.
- **W11 Decisions.** Choosing an option stages it; the owner can add a reason and then presses Record answer.
- **W12 Keys.** The web keeps the browser's conventions in place of S54: in the tree, Left collapses or moves to the parent and Right expands or enters; in a tab bar the arrows move between tabs; Alt+Left is browser history. `Ctrl`/`⌘`+`K` also opens the command palette, and `?` opens the key list.
- **W13 Pointer.** Every action is reachable by pointer and by keyboard. At phone widths a control is at least 40px high, the size a finger needs.
- **W14 Narrow windows.** On a phone, trailing chips and metadata move under the title, a drawer title takes the full width and the active tab stays in view. No column of a table is hidden: the Files table reflows by the width of its panel.
- **W15 Updates.** The page updates live. There is no refresh key; a failed read offers Retry.
- **W16 Colour and theme.** Colours come from the [portal tokens](../../src/admin/tokens.css). The theme follows the system or is set to Light or Dark.
- **W17 Unavailable projects.** The line "Unavailable projects: N" of S50 expands in place to list each project with its cause, fix and retry; the page below it stays where it was.

## Terminal (TUI)

A terminal is a grid of cells with one layer, no hover and no smooth motion. It may have no pointer, a common size is 80 by 24 cells, and the user's terminal owns the final colours.

- **T1 Layout.** From top to bottom: the scope bar, the view bar, a sub-bar, the list with a rail beside it, and a footer of key hints. Bars take one row each because rows are the scarce dimension.
- **T2 Scope.** The scope bar holds one tab per project: All Projects first, then the project the TUI was started in, then the others. Tab and Shift+Tab cycle the tabs. When the tabs do not fit, the bar keeps the active tab and ends with `+N` for the tabs not shown, as `+N(!)` when one of them cannot be read. A sidebar would take columns the list needs. A tab shows its attention count as `(n)` and `(!)` when the project cannot be read.
- **T3 Start.** A TUI started inside a registered project opens on that project's tab. Started in a folder whose ledger is not registered, it opens scoped to that folder, says "This folder is not registered. Press R to register it." and offers `R`, which opens the Register form with that folder filled in.
- **T4 Views in scope.** In a project tab the view bar reads `4 Tasks`, `5 Flows` and `6 Files`; in All Projects it reads `4 All tasks`, `5 All flows` and `6 All projects`; below 90 columns these shorten to `4 Tasks` and `5 Flows`, because the scope bar names the scope. The six number slots are reused because a second bar of tabs would cost a row.
- **T5 Segments.** The sub-bar holds the view's segments on the right, cycled with `v` and `V`. The Flows segments show their counts from 100 columns; six counted segments do not fit a narrower sub-bar.
- **T6 Preview.** The rail previews the selected row and follows every move of the selection (S34). Below 110 columns the preview sits under the list. Under the preview the rail shows the totals of the workspace or project. The preview's title line has no status glyph before the title; its status line gives the status in words. For a task with a flow its flow line shows the flow state as glyph and word, with the budget and the wait key (S8, S8a).
- **T7 Inspecting.** Enter opens a full-page inspector that replaces the list, because a cell grid cannot keep a list readable under a panel. It has the six parts of S33 as tabs. Tab changes the tab; Right opens the selected row inside the inspector (S54). Esc or Backspace goes back one layer.
- **T8 Selection.** The selected row is filled, because cells cannot draw an outline. Its first cell stays on the canvas colour and holds a half-cell `▌` bar in the edge colour, so the bar touches neither the fill nor the list surface.
- **T9 Row form.** Each record type has one row form in every view: an ID column, the title, then right-aligned fields. In lists without indentation the ID column is as wide as the longest ID shown; in trees the flow mark and the title follow the ID, each after one space (T10). Tags and counts are padded, so each column starts at the same cell on every row.
- **T10 Tree rows.** A task row starts with two cells of indentation per level, a fold mark, ID, the flow mark (`◌` for no flow, otherwise the glyph of S7, S8) and title, then child progress `[1/2]`, and the status as its coloured word in one fixed column (`In progress`); the fixed column lets the status of every row be read down the list. Where the layout shortens or drops the word, the status is its glyph in square brackets (`[◐]`) and the flow mark stays bare after the ID. A row has no status glyph in its first column. In Needs you the group heading carries the status of the Blocked and In progress groups, and the titles of all groups start in the same column; decision rows keep `?` and `✓`. The flow word and the wait key show in the preview of the selected row (T6). The Tasks views also offer a text filter beside the four filters of S27a.
- **T11 Tree folding.** In a tree, Left folds a branch or moves to the parent and Right unfolds or moves to the first child. On a row with nothing to fold the arrows go back and open (S54).
- **T12 Budget in a row.** A budget in a row reads `3/8r`, the short form of S20 for a narrow column.
- **T13 Section colour.** In Needs you and Decisions a row's text takes its section's role (S24). A terminal has no card edge or chip background to carry it.
- **T14 Layers.** Lists and boxes sit on the surface, the rail and the inspector page on the canvas behind them, bars on a third tone. An overlay dims what is behind it and never drops it to black.
- **T15 Themes.** The themes are Terminal, Light and Dark. Terminal maps the roles of S22 to the user's 16 colours. Light and Dark keep their contrast in 256-colour terminals. Values are in the [terminal palette](../../src/tui/theme.rs).
- **T16 Search.** Search opens over the list. Its filter row is one line of cells, so one control cycles closed hidden, closed shown, archived shown (S36), starting at closed shown, and a summary line states scope, mode and that state, for example `In BCN · Best match · closed shown`. Space enters a filter. In a filter, Left and Right move over the values, Space toggles the value shown and `x` clears the filter. Esc leaves the filter before it closes search. Ctrl+R resets the filters. An archived hit shows the word "Archived" in the muted colour.
- **T17 Projects.** `R` registers a project when no answered decision or archived branch is selected (S53). `p` opens the projects view, whose All registered segment ends with "Register project…"; `P` opens the project picker, which ends with the same row.
- **T18 Review.** Decision answers are reviewed before they are recorded. Other writes are recorded by Ctrl+S from a form that shows every field and names Ctrl+S in its footer. The status form records with Enter; removing a link is confirmed with Enter.
- **T19 Leaving and refreshing.** `q` or Ctrl-C quits. `?` opens the key list. The list updates live; `r` retries a failed read. `i` shows details, `]` loads older rows and `o` opens the owning task; a footer hint can be clicked and does what its key does.
- **T20 Narrow terminals.** Below 100 columns each row moves its right-hand fields to a second line when they would cover the title; unused rows under a short list go to the preview. Where a status-change sentence does not fit, " on" is dropped, then the change is shown as status chips (`○ Planned → ■ Blocked`); the recent-events rail always uses the chips.
- **T21 Unavailable projects.** The line "Unavailable projects: N" of S50 sits where the banner would; opening the line (Enter, S52) lists each project with its cause, fix and retry in a layer over the list, and Esc or Backspace returns to the view with its selection.

## Pi workbench

The workbench is a pane inside Pi. It shares the terminal with Pi's prompt, its height is whatever Pi leaves, and its colours and some keys belong to the host. The terminal constraints above apply as well.

- **P1 Host.** The workbench opens with `/ori`. Esc closes it from any depth and returns to Pi, because a pane inside another program must be left with one key. F4 maximizes or restores the pane without losing the place.
- **P2 Layout.** From top to bottom: project tabs, view tabs, the list and a reader, and a line of key labels. From 96 columns the reader sits beside the list (S34), which takes 37% of the width; below that the list sits above the reader. The reader's text is at most 84 columns wide. Below 24 by 8 cells the workbench asks for more space.
- **P3 Scope.** The tabs are All Projects, then the working project when Pi's directory belongs to a registered project, then projects opened with `p`. Only opened projects get a tab because the pane is narrow. All Projects and the working project stay pinned; Shift+P closes another tab; Tab and Shift+Tab cycle. A tab shows `(n)` and `(!)` as in T2. When the tabs do not fit, the bar keeps the active tab and ends with `+N` for the tabs not shown, as `+N(!)` when one of them cannot be read (T2).
- **P4 Start.** A workbench opened inside a registered project opens on that project's tab.
- **P5 Views.** The view tabs follow S1 and S2 with the keys of S51. In a project tab view 6 is Files, as in T4. Search opens as a page of its own, because the pane has no layer to put a dialog on.
- **P6 Inspecting.** The reader shows the selected record and Enter expands it. A task is one reader with the six parts of S33 as sections in that order, and its Flow part shows the flow word and the wait key (S8); the pane's height leaves no row for a second tab bar. Backspace goes back.
- **P7 Selection and colour.** The selected row uses the host's selected-row colour and is led by `▌`. The roles of S22 map to the host theme's colours; In progress uses the text colour, and so do agents, because the host theme has no teal; the hues belong to the host.
- **P8 Row form.** Rows follow the row form of T9: ID, flow mark (S8), title, status as its word, child progress `[1/2]`; a flow row shows the flow state as glyph and word in place of the status. Beside a reader a row takes two lines, because the list column is narrow. When the status word does not fit beside the title, the status shortens to its glyph in square brackets (`[◐]`), and the title gives way before the glyph is dropped. A flow row shortens from glyph and word to the word, then to the glyph; a waiting flow row is the exception: its narrow form keeps the wait key, the glyph followed by `await: <key>` (`◐ await: coastguard-review`), and is tried before the word alone.
- **P8a Animation.** S8a applies in Pi where the host lets the extension redraw on a timer; where it does not, the still forms show.
- **P9 Counts.** The header has one counter cell: the position in the list as `i/N`, with `+` while more can be loaded. Segments carry their counts.
- **P10 Segments and filters.** `v` and `V` cycle a view's segments. `f` opens the filter sheet, which holds every filter of the view because the pane has no row for them; Ctrl+S applies it and F2 leaves it.
- **P11 Keys.** The keys of S51–S54 apply. Esc, Backspace and the function keys keep their Pi meanings: F1 opens the actions menu, F2 leaves a form or search input, F4 resizes. `?` also opens the actions menu, which lists the keys. `R` reopens or restores only; a project is registered from the actions menu or the last row of the project list (P16).
- **P12 Decision options.** In the reader of an open decision, `1`–`9` choose an option; from a list, Enter opens the decision first. Elsewhere the digits open views.
- **P13 Search.** Every result row has a status column, which reads "Archived" for an archived task (S41). Mode, the closed state, type, status and field are fields of the filter sheet, and Ctrl+R in the sheet resets them. The scope of a search is the active tab.
- **P14 Timeline.** The timeline loads 25 events at a time and `]` loads older ones. When new events arrive while the owner reads older ones, "New activity" appears and `r` returns to the newest page, so the reader does not move under the owner.
- **P15 Files.** In the Files reader `s` saves a copy of a stored file to a local path.
- **P16 Projects.** `p` opens the projects menu, which ends with "Register project…". The All projects list shows every registered project in the order the daemon lists them, sorted by project path, whether or not it has a tab, because only opened projects have tabs (P3), and ends with the same row. The path defaults to the working directory, or to the nearest unregistered project root above it.
- **P17 Writes.** Ctrl+S shows the review and a second Ctrl+S records the change. Backspace returns from the review to editing. F2 and Esc keep the typed text for the session.
- **P18 Changed elsewhere and lost replies.** When the record changed, the draft is kept and Ctrl+R adopts the latest revision (S49). When a reply was lost, `!` reviews the same request for a retry and `d` abandons it.
- **P19 Refresh.** `r` refreshes the view; the newest page also updates on its own.
- **P20 Badge.** Outside the workbench, Pi shows a badge with the attention count of S21 for the working project, or across projects when the directory is not registered. Browsing another tab does not change the badge.
- **P21 Pointer.** Where the host supports a mouse, tabs, rows, actions, options and key labels can be clicked, and the wheel moves the selection or scrolls the reader.
- **P22 Unavailable projects.** The line "Unavailable projects: N" of S50 sits above the list; opening the line (Enter, S52) lists each project with its cause, fix and retry in the reader, and Backspace returns to the list.

Keep the [Pi controls](../../pi/README.md) and the [standalone shortcuts](../../README.md#interactive-clients) in step with these rules.

## Walk through a decision

An owner opens **Needs you** and sees a question about a harbour beacon. The project label and parent link show which installation is involved (S3). The owner opens the task, checks the revision of an attached report (S14, S15) and returns to the question with the selection where it was (S55).

On the web, choosing an option stages it, and the owner can add a reason before pressing **Record answer** (W11). In the terminal interfaces the answer is shown for review before it is recorded (T18, P17). If another session changes the options meanwhile, the interface shows the change and requires a fresh choice, because a position can now mean something different (S49).

After the save, the interface shows the recorded answer and offers to reopen it when that is allowed (S44). The timeline holds the durable record (S30).

## Review a change

1. Open two projects with matching IDs. Switch scope while a preview loads. The title, evidence and action target still refer to the selected project (S3).
2. Try an empty queue, an unreadable project and a connection loss. The owner can tell them apart and recover without losing a draft (S25, S49, S50).
3. Inspect a deep branch with a long wait key at 390 pixels and at 80×24 cells, then on a wide display. Titles are readable, actions reachable and detail complete (S9, W14, T20, P2).
4. Complete a decision using only the keyboard, then with the pointer where supported. Check focus, cancellation, conflicting edits and the timeline entry after the save.
5. Check the result in light and dark, and in the terminal with colours supplied by the user (W16, T15, P7).
