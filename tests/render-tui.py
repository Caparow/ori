"""Capture real terminal cells, their SGR styles and palette-specific visual renders."""
import argparse
from contextlib import ExitStack
from io import StringIO
import os
import re
from pathlib import Path
from support import terminal as tui
from support import terminal_colors as colors
import shutil
import signal
import subprocess
import tempfile

from support import portal_fixture as portal
from support.daemon import Daemon, start_daemon
from rich.console import Console
from rich.terminal_theme import TerminalTheme
from rich.text import Text

BASE16 = [(0,0,0),(205,49,49),(13,188,121),(229,229,16),(36,114,200),(188,63,188),(17,168,205),(229,229,229),
          (102,102,102),(241,76,76),(35,209,139),(245,245,67),(59,142,234),(214,112,214),(41,184,219),(255,255,255)]
PALETTES = {
    "dark": TerminalTheme((24,24,30), (220,222,228), BASE16[:8], BASE16[8:]),
    "light": TerminalTheme((255,255,255), (24,24,30), BASE16[:8], BASE16[8:]),
}


RAIL_MIN_WIDTH = tui.RAIL_MIN_WIDTH
NEEDS_YOU_GROUPS = ("DECISIONS", "BLOCKED", "WAITING ON A REPLY", "IN PROGRESS")
UNREADABLE_PROJECTS = ("garbage", "locked", "moved")
rail_columns = tui.rail_columns
STATUS_COLUMNS = 11
LIST_MARGIN = 2
BELOW_PREVIEW_MIN_ROWS = 3
PREVIEW_LABEL_COLUMNS = 12
RECENT_CLOCK = re.compile(r"^ (\d\d:\d\d) (\S+)")
HINT_ROW = re.compile(r"^(Enter|R) \S")
LONGEST_TAG = "lantern-" * 6
THREE_TAGS = ("api", "auth", "v2")
SIXTEEN_TAGS = ("api", "auth", LONGEST_TAG, *(f"berth-{number:02}" for number in range(1, 14)))


def check_browse_layout(view, screen, width, fixture):
    lines = screen.splitlines()
    rail = rail_columns(width)
    if view == "all-projects-register":
        assert any("▌" in line and "Register project…" in line for line in lines), screen
        assert "PREVIEW" not in screen and "┌─" not in screen, screen
    if view == "all-tasks":
        end = width - rail - LIST_MARGIN
        statuses = {line[end - STATUS_COLUMNS:end].rstrip() for line in lines}
        assert {"In progress", "■ Blocked"} <= statuses, screen
    if view == "all-projects":
        check_project_counts(screen, width)
    check_chrome(view, screen, width)
    check_tree_start(view, screen, width)
    check_below_preview(view, screen, width)
    check_recent_events(view, screen, width)
    check_inspector_rows(view, screen, width)
    check_flow_tab(view, screen, width)
    if width >= RAIL_MIN_WIDTH and view in ("needs-you", "all-tasks"):
        check_rail(view, screen, width)
    if width >= RAIL_MIN_WIDTH and view == "needs-you":
        check_recent_pairs(screen, width)
    if view in ("needs-you", "project"):
        scoped = view == "project"
        badge = lambda name: f"{name} ({fixture['attention'][name]})"
        assert (f"[{badge('BCN')}]" if scoped else "[All Projects]") in lines[0], screen
        assert all(label in lines[0] for label in (badge("ATL"), badge("ATL2"), badge("BCN"), "HRB")), screen
        needs_you = fixture["attention"]["BCN"] if scoped else fixture["attention_total"]
        if not scoped or width >= 100:
            assert f"1 Needs you ({needs_you})" in lines[1], screen
        else:
            assert "1  2  3  4 Tasks  5  6" in lines[1], screen
        if scoped:
            assert "Open  All  Archived" in lines[1], screen
        if rail:
            body = lines[2:-1]
            assert all(line[width - rail - 1] == "│" and len(line.rstrip()) <= width for line in body), screen
            context = "\n".join(line[width - rail:] for line in body)
            assert "PREVIEW ·" in context and ("BCN STATUS" if scoped else "WORKSPACE STATUS") in context, screen
            assert ("Active flows" if scoped else "RECENT EVENTS") in context, screen
        else:
            assert "PREVIEW" in screen, screen


RECENT_FREE_ROWS = 8
FLOW_ROWS_MIN_HEIGHT = 30
RECENT_VIEWS = ("decisions", "project", "all-flows", "project-files", "all-projects")
FLOW_VIEWS = ("task-flow", "flow-wait", "flow-paused", "flow-closed", "flow-below")
MINIMUM_SUBTASK_ROWS = 3
GRID_TITLE_COLUMN = 12
GRID_ROW = re.compile(r"^(?:  | ▌)(BCN-[A-Z]-\d+) +(\S)")
FLOW_EVENT = re.compile(r"^[ ▌]{1,3}(?:R\d+)? +(\d\d:\d\d) (\[[A-Z_]+\]) +(\S)")
FIRST_TREE_ROW = 3
TIMELINE_CATEGORY_MIN_WIDTH = 120
TREE_ROWS_80X24 = 16


def check_chrome(view, screen, width):
    """E6: a right-aligned group ends two columns before the edge; T4: the timeline category is not cut."""
    rows = screen.splitlines()
    for index, row in enumerate(rows[:2]):
        text = row.rstrip()
        group = (index == 0 and text.endswith("Tab project")) or (index == 1 and (text.endswith(": commands") or "Open  All  Archived" in text))
        if group:
            assert len(text) == width - 1, f"E6: right group ends at column {len(text) - 1}, expected {width - 2}: {row!r}"
    assert "ori tui · :" not in rows[1] and not re.search(r" / [A-Z ]+  ·|\b\d+ rows\b", rows[1]), rows[1]
    if view == "timeline":
        assert not re.search(r"Decision \w*…", screen), "T4: category cut"
        assert width < TIMELINE_CATEGORY_MIN_WIDTH or "Decision answered" in screen, "T4: category not shown whole"


def check_tree_start(view, screen, width):
    """E10: the first tree row follows the heading rows directly."""
    if view != "project":
        return
    lines = screen.splitlines()
    first = next(i for i, line in enumerate(lines) if "BCN-T-3 " in line and "▾" in line)
    assert first == FIRST_TREE_ROW, f"E10: first tree row at {first}"
    if width == 80:
        rows = [line for line in lines[first:] if "BCN-" in line and "PREVIEW" not in line]
        assert len(rows) == TREE_ROWS_80X24 and "↓ 19 more rows" in screen, f"E10: {len(rows)} tree rows"


def check_below_preview(view, screen, width):
    """E3: the below-list preview shows what the view needs, in as many rows as the list leaves free."""
    if width != 80:
        return
    lines = screen.splitlines()
    top = next((i for i, line in enumerate(lines) if line.startswith(" ── ") and (" PREVIEW · " in line or " FLOW · " in line or " EVENT · " in line)), None)
    if view in ("all-flows", "timeline", "needs-you", "decisions", "project"):
        assert top is not None, f"E3: no below-list preview in {view}"
        body = lines[top + 2:-1]
        assert lines[top].split("──")[-1].strip("─ ") == "", f"E3: stale text in the heading row: {lines[top]!r}"
    if view == "all-flows":
        assert any(row.startswith(" wait ") for row in body), f"E3: no wait row {body}"
        assert len(body) >= 3, f"E3: {len(body)} fact rows"
    if view == "timeline":
        assert any("category" in row for row in body), body
    if view == "needs-you":
        assert any("options" in row for row in body), body
    if view == "project":
        assert len(lines[top:-1]) >= BELOW_PREVIEW_MIN_ROWS, lines[top:]


def check_recent_events(view, screen, width):
    """T2: the rail shows recent events whenever it has room, and never on the timeline."""
    if width < RAIL_MIN_WIDTH:
        return
    rail = [row.rstrip() for row in rail_rows(screen, width)[tui.CHROME_ROWS:-1]]
    present = any("RECENT EVENTS" in row for row in rail)
    if view == "timeline":
        assert not present, "T2: recent events on the timeline"
    if view in RECENT_VIEWS:
        trailing = 0
        for row in reversed(rail):
            if row.strip("│ ") or row.startswith("└"):
                break
            trailing += 1
        assert present or trailing < RECENT_FREE_ROWS, f"T2: {trailing} free rail rows and no recent events"


def check_inspector_rows(view, screen, width):
    """E8 and E4: summary metadata joins parts with one separator; decisions and subtasks share one grid."""
    lines = screen.splitlines()
    if view in ("task-work", "task-metadata"):
        meta = next(line for line in lines if line.startswith("  │") and ("Task · " in line or "Milestone · " in line or "Subtask · " in line or " · " in line))
        assert "· ·" not in meta and not meta[3:].startswith(" ·"), f"E8: {meta!r}"
        assert meta[3:].startswith(("Task · ", "Milestone · ", "Defect · ", "Subtask · ", "BCN")), f"E8: {meta!r}"
    if view == "task-work":
        rows = [GRID_ROW.match(line) for line in lines]
        rows = [match for match in rows if match]
        for match in rows:
            assert match.start(2) == GRID_TITLE_COLUMN, f"E4: title column {match.start(2)} in {match.string!r}"
        if width == 80:
            assert len(rows) >= 2 * MINIMUM_SUBTASK_ROWS, f"E4: {len(rows)} grid rows"
            subtasks = [m for m in rows if re.search(r"(?:Planned|In progress|Blocked|Closed|Rejected|Paused)\W*$", m.string)]
            assert len(subtasks) >= MINIMUM_SUBTASK_ROWS, f"E4: {len(subtasks)} subtask rows"


def check_flow_tab(view, screen, width):
    """E1, T3, E7: flow timeline rows share the clock and title columns; the heading carries its count."""
    if view not in FLOW_VIEWS:
        return
    lines = screen.splitlines()
    assert any(re.match(r"^  Flow timeline  \d+\+?(?:  ·  .+)?$", line.rstrip()) for line in lines), f"T3: no 'Flow timeline  N' heading"
    rows = [match for line in lines if (match := FLOW_EVENT.match(line))]
    if not rows and len(lines) < FLOW_ROWS_MIN_HEIGHT:
        return
    assert rows, "E1: no flow timeline rows"
    assert len({m.start(1) for m in rows}) == 1, f"E1: clock columns {sorted({m.start(1) for m in rows})}"
    assert len({m.start(3) for m in rows}) == 1, f"E1: title columns {sorted({m.start(3) for m in rows})}"
    box = [line for line in lines if line.startswith("  │")]
    for line in box:
        assert not re.search(r"\S ·$", line.rstrip(" │")), f"E7: line breaks inside a fact: {line!r}"


def rail_rows(screen, width):
    return [line[width - rail_columns(width):] for line in screen.splitlines()]


def preview_body(screen, width):
    """Rows inside the preview box of the rail, borders stripped."""
    rail = rail_rows(screen, width)
    top = next(i for i, row in enumerate(rail) if row.startswith("┌"))
    bottom = next(i for i in range(top + 1, len(rail)) if rail[i].startswith("└"))
    return [row[1:-1] for row in rail[top + 1:bottom]]


def check_rail(view, screen, width):
    """E2: label cells keep their words and the hint is one footer row."""
    body = preview_body(screen, width)
    for row in body:
        assert not row[:PREVIEW_LABEL_COLUMNS - 1].rstrip().endswith("…"), f"E2: truncated label in {row!r}"
        assert "[Enter]" not in row and "[a]" not in row and "[w]" not in row and "[R]" not in row, f"E2: bracketed hint {row!r}"
    hints = [i for i, row in enumerate(body) if HINT_ROW.match(row)]
    if view in ("needs-you", "all-tasks"):
        assert len(hints) == 1, f"E2: {len(hints)} hint rows in {body}"
        assert hints[0] == len(body) - 1, f"E2: the hint row is not the last row: {body}"
        assert body[hints[0]].startswith("Enter ") and len(body[hints[0]].rstrip()) <= len(body[0]), body


def check_recent_pairs(screen, width):
    """E5: the actor line starts in the column of the task ID on the clock line above."""
    rail = rail_rows(screen, width)
    pairs = 0
    for row, following in zip(rail, rail[1:]):
        if match := RECENT_CLOCK.match(row):
            actor = len(following) - len(following.lstrip())
            assert actor == row.index(match[2]), f"E5: actor column {actor} differs from the ID column in {row!r} / {following!r}"
            pairs += 1
    assert pairs >= 2, "E5: no recent pairs"


def check_project_counts(screen, width):
    """E9: the project counts share their columns and a count of one reads in the singular."""
    rail = rail_columns(width) + 1 if width >= RAIL_MIN_WIDTH else 0
    rows = [line[:width - rail] for line in screen.splitlines() if " open · " in line and " dec · " in line]
    assert len(rows) >= 3, screen
    for separator in ("open ·", "dec ·"):
        assert len({row.index(separator) for row in rows}) == 1, f"E9: {separator!r} columns differ: {[row.index(separator) for row in rows]}"
    assert len({len(row.rstrip()) for row in rows}) == 1, f"E9: counts are not right-aligned: {[len(row.rstrip()) for row in rows]}"
    assert not re.search(r"\b1 flows\b", screen), "E9: '1 flows'"
    assert any(re.search(r"\b1 flow\b", row) for row in rows), "E9: no singular flow count"


SETTLED_VIEWS = {
    "decision-toast": (lambda screen: "Loading selected task…" not in screen,
                       "preview pane still shows 'Loading selected task…'"),
    "move-result": (lambda screen: "IDs changed because the task left" in screen and "Loading tasks…" not in screen,
                    "the move result has not replaced the loading list"),
}


def capture(terminal, output, theme, view, width, height, heading, hint, observed, ansi=None, *, attention_total):
    stem = f"{theme}-{width}x{height}-{view}"
    loaded = {
        "project-picker": tui.project_picker,
        "decisions-answered": lambda screen: "▌" in screen,
        "all-flows": lambda screen: "Waiting" in screen.splitlines()[1] or "Active" in screen.splitlines()[1],
        "offline": lambda screen: "Showing data from" in screen,
        "project": lambda screen: tui.loaded_project(screen) and "Verify the light sequence." in screen,
        "empty-project": lambda screen: "Loading…" not in screen.splitlines()[-1],
        "all-tasks": lambda screen: "replacement motor" in screen and "■ Blocked" in screen,
        "decision-toast": lambda screen: f"Needs you ({attention_total - 1})" in screen.splitlines()[1] and "── DECISIONS ──" in screen,
    }.get(view)
    settled = SETTLED_VIEWS.get(view)
    if ansi is None and settled:
        terminal.frame(settled[0], f"{stem}: {settled[1]}")
    if ansi is None:
        ansi = terminal.decisions_ready() if view == "decisions" else terminal.ready(heading, hint, loaded=loaded)
    assert theme == "terminal" or "38;2;" in ansi, f"{stem}: tmux did not keep RGB colours"
    screen = tui.plain_capture(ansi)
    assert not re.search(r"You +is", screen), screen
    if view in ("task-history-status", "decision-history"):
        colors.check_layout(view, colors.cells(ansi), width, theme)
    if width == 160 and view in ("task-work", "unlink", "task-history-status"):
        rows = [match for line in screen.splitlines()
                if (match := re.search(rf"│[ ▌](\S+) +({tui.AGE}) +\S", line))]
        assert rows, screen
        actors = {row[1] for row in rows}
        assert all(not actor.endswith("…") or len(actor) >= 9 for actor in actors), actors
        assert len({row.start(2) for row in rows}) == 1, screen
        if view != "task-history-status":
            assert len({actor for actor in actors if actor.startswith("harbour-")}) == 1, actors
            for verb in ("started", "finished"):
                assert f"{verb} pass round-3" in screen, screen
    if theme == "terminal":
        colors.check_terminal(view, f"{width}x{height}", ansi, False)
    else:
        colors.check_contrast(theme, view, colors.cells(ansi), stem, observed)
    (output / (stem + ".txt")).write_text(screen)
    (output / (stem + ".ansi")).write_text(ansi)
    palettes = ("dark", "light") if theme == "terminal" else (theme,)
    for palette in palettes:
        console = Console(file=StringIO(), width=width, height=height, record=True, color_system="truecolor")
        console.print(Text.from_ansi(ansi.rstrip("\n")), soft_wrap=True)
        label = f"terminal-{palette}" if theme == "terminal" else theme
        title = f"{label}-{width}x{height}-{view}"
        svg = output / f"{title}.svg"
        console.save_svg(str(svg), title=title, theme=PALETTES[palette])
        if renderer := shutil.which("rsvg-convert"):
            subprocess.run([renderer, "--output", str(svg.with_suffix(".png")), str(svg)], check=True, timeout=30)
    return screen


def record_loading(binary, directory, stack, theme, width, height, record):
    """The first paint while the daemon does not answer: a private daemon is stopped with SIGSTOP and always continued."""
    private = directory / "loading"
    private.mkdir()
    server = Daemon(stack, str(binary), private / "registry", os.environ)
    daemon = server.process
    stack.callback(daemon.send_signal, signal.SIGCONT)
    port = int(server.cli[2])
    terminal = tui.Terminal(stack, private, binary, port)
    terminal.resize(width, height)
    daemon.send_signal(signal.SIGSTOP)
    terminal.launch(theme=theme)

    previous = None

    def stopped():
        nonlocal previous
        ansi = terminal.tm("capture-pane", "-p", "-e", "-N")
        stable = ansi == previous
        previous = ansi
        lines = tui.plain_capture(ansi).splitlines()
        if stable and "Loading…" in "\n".join(lines) and len(lines) == height and lines[0].strip() and lines[-1].strip():
            return ansi

    ansi = tui.poll(stopped, terminal.raw_screen)
    screen = record("loading", "Loading…", ansi=ansi, terminal=terminal)
    assert "Loading…" in screen
    daemon.send_signal(signal.SIGCONT)
    terminal.wait("No projects yet")
    terminal.finish()


TASK_SECTION_ROWS = tui.TASK_SECTION_ROWS
PAGED_DECISIONS = 60
PAGED_SUBTASKS = 51


def record_paging(binary, directory, stack, theme, width, height, record):
    """S59: page an Inspector section, the decision list and a task tree."""
    private = directory / "paging"
    private.mkdir()
    server = Daemon(stack, str(binary), private / "registry", os.environ)
    daemon = server.process
    stack.callback(daemon.send_signal, signal.SIGCONT)
    cli = server.cli
    admin = portal.Admin(cli)
    folder = private / "Paged"
    folder.mkdir()
    project = str(folder)
    admin.call("project_add", project=project, key="PGN")
    parent = admin.add(project, "task", "Refit every lamp", tui.OWNER)
    for number in range(1, PAGED_SUBTASKS + 1):
        admin.add(project, "sub_task", f"Refit lamp {number}", tui.OWNER, parent=parent)
    for number in range(1, PAGED_DECISIONS + 1):
        admin.add(project, "decision", f"Which lamp {number}?", tui.OWNER, options=["First", "Second"])
    terminal = tui.Terminal(stack, private, binary, cli[2])
    terminal.resize(width, height)

    terminal.launch(project=project, theme=theme)
    terminal.wait("Refit every lamp")
    terminal.keys("Enter")
    terminal.wait("Refit lamp 1")
    terminal.keys(*["Down"] * TASK_SECTION_ROWS)
    terminal.wait_row("▌", "Load more")
    screen = record("paged-inspector", "Load more", "] load more", terminal=terminal)
    assert screen.splitlines()[-1].rstrip().endswith(f"{TASK_SECTION_ROWS}/{TASK_SECTION_ROWS}+"), screen

    def empty_preview(screen):
        assert "PREVIEW" not in screen and "┌─" not in screen, screen
        if width >= RAIL_MIN_WIDTH:
            rail = rail_rows(screen, width)[tui.CHROME_ROWS:-1]
            assert re.fullmatch(r" ── PAGED STATUS ─{2,}", rail[0].rstrip()), screen
            totals = (("Open decisions", PAGED_DECISIONS), ("Blocked tasks", 0),
                      ("Flows waiting", 0), ("Active flows", 0))
            for row, (label, count) in zip(rail[1:5], totals, strict=True):
                assert re.search(rf"{label} +{count} *$", row), screen

    terminal.launch(project=project, theme=theme)
    terminal.wait("Refit every lamp")
    terminal.keys("2")
    terminal.wait("Which lamp 1?")
    terminal.keys("End")
    terminal.wait_row("▌", "Load more")
    screen = record("paged-list", "Load more", "] load more", terminal=terminal)
    assert "50/50+" in screen.splitlines()[-1], screen
    empty_preview(screen)

    previous = None

    def reading():
        nonlocal previous
        ansi = terminal.tm("capture-pane", "-p", "-e", "-N")
        stable = ansi == previous
        previous = ansi
        lines = tui.plain_capture(ansi).splitlines()
        if stable and any("▌" in line and "Loading…" in line for line in lines) and len(lines) == height and lines[-1].strip():
            return ansi

    def load_page(view):
        daemon.send_signal(signal.SIGSTOP)
        try:
            terminal.keys("Enter")
            ansi = tui.poll(reading, terminal.raw_screen)
        finally:
            daemon.send_signal(signal.SIGCONT)
        screen = record(view, "Loading…", ansi=ansi, terminal=terminal)
        assert "load more" not in screen.splitlines()[-1], screen
        empty_preview(screen)

    load_page("paged-list-loading")
    screen = terminal.wait_row("▌", "Which lamp 51?", full_screen=True)
    assert "Load more" not in screen and f"/{PAGED_DECISIONS}" in screen.splitlines()[-1], screen

    terminal.launch(project=project, theme=theme)
    terminal.ready("Refit every lamp", "] load more")
    terminal.keys("End")
    empty_preview(terminal.wait_row("▌", "Load more", full_screen=True))
    load_page("paged-tree-loading")
    terminal.wait_row("▌", f"Refit lamp {PAGED_SUBTASKS}")
    terminal.finish()


def record_tags(binary, directory, stack, session, record, theme, width):
    """Task tags on their own daemon, so the shared fixture's counts and rows stay as they are."""
    cli = start_daemon(stack, str(binary), directory / "tags-registry", os.environ)
    admin = portal.Admin(cli)
    folder = directory / "Tagged"
    folder.mkdir()
    project = str(folder)
    admin.call("project_add", project=project, key="TAG")
    add = lambda title, **fields: admin.add(project, "task", title, tui.OWNER, **fields)
    untagged = add("Sweep the pier")
    add("Label one buoy", tags=["api"])
    three = add("Label three buoys", tags=list(THREE_TAGS))
    sixteen = add("Label sixteen buoys", tags=list(SIXTEEN_TAGS))

    def launch():
        session.launch(project=project, theme=theme, port=cli[2])
        session.wait("Sweep the pier")

    def select(task):
        session.select_row(tui.Terminal.row_pattern(task).search, 4)
        session.wait(f"PREVIEW · {task}")

    for view, task, tags in (("tags-preview-none", untagged, ()), ("tags-preview", three, THREE_TAGS),
                             ("tags-preview-sixteen", sixteen, SIXTEEN_TAGS)):
        launch()
        select(task)
        screen = record(view, f"PREVIEW · {task}")
        context = [line[-rail_columns(width):] if width >= RAIL_MIN_WIDTH else line for line in screen.splitlines()]
        rows = [index for index, line in enumerate(context) if line.strip(" │").startswith("tags ")]
        if not tags:
            assert not rows and "#" not in screen, screen
            continue
        assert len(rows) == 1, screen
        assert "#api #auth" in context[rows[0]], screen
        if tags == THREE_TAGS:
            assert "#v2" in context[rows[0]], screen
        else:
            # The rail shows two lines of tags and the below-list preview one; the Inspector has the rest.
            cut = rows[0] + (1 if width >= RAIL_MIN_WIDTH else 0)
            assert context[cut].rstrip(" │").endswith("…"), screen

    launch()
    select(sixteen)
    session.keys("Enter")
    screen = record("tags-inspector", "History")
    shown = screen.split()
    assert "Tags" in shown and all(f"#{tag}" in shown for tag in SIXTEEN_TAGS), screen

    launch()
    session.keys("f")
    session.wait("apply filters")
    session.keys("Tab")
    session.type("auth, api")
    session.keys("C-s")
    screen = record("tags-filter", "· tags:api,auth")
    assert "· tags:api,auth  X clear" in screen.splitlines()[1], screen
    listed = [match[1] for line in screen.splitlines() if (match := re.match(r"^  [ ▌] · (TAG-T-\d+) ", line))]
    assert sorted(listed) == sorted((three, sixteen)), screen

    launch()
    session.keys("/")
    session.wait("Best match")
    session.type("auth")
    session.wait_row("Tags", "#auth")
    session.keys("BTab", "Space")
    session.wait("Esc leave")
    session.keys("Space")
    session.wait("#api ✓ (1)")
    session.keys("Right", "Space")
    session.wait("#auth ✓ (2)")
    session.keys("Escape")
    session.wait("Tag: #api, #auth")
    screen = record("tags-search", "Tag: #api, #auth")
    x, top, right, bottom = session.modal_bounds(screen, "Search")
    body = [line[x + 1:right].lstrip() for line in screen.splitlines()[top + 1:bottom]]
    hits = [match[1] for line in body if (match := re.match(r"▌?(TAG-T-\d+) ", line))]
    assert sorted(hits) == sorted((three, sixteen)), screen
    assert any(re.search(r"Tags +#api #auth", line) for line in screen.splitlines()), screen

    launch()
    select(three)
    session.keys("Enter")
    session.wait("History")
    session.keys("e")
    session.wait(f"Edit {three}")
    session.keys("Tab", "Tab", "Tab", "Tab")
    session.wait_row("api, auth, v2", "▌")
    screen = record("tags-edit", "api, auth, v2", "Ctrl+S save")
    assert "optional, comma-separated" in screen, screen


def record_work(session, admin, project, theme, record):
    title = "Review the harbour lights"
    peer_title = ("Compare the approach lights with the latest harbour chart and verify "
                  "the flash sequence from both ends of the channel before the night crossing")
    task = admin.add(project, "task", title, tui.OWNER)
    peer = admin.add(project, "task", peer_title, tui.OWNER)
    scope = dict(project=project, task=task, author=tui.OWNER)
    admin.call("task_link", **scope, relation="relate", targets=[peer])
    note = "Check the north buoy at dusk.\n\nConfirm the bearing from the café."
    admin.call("task_note", **scope, text=note)
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.filter_tasks(task)
    session.wait_row("▌", task, title)
    session.keys("Enter")
    link = record("task-link", f"▌ {peer} · Relates to")
    session.keys("Down")
    session.wait_row("▌", "Confirm the bearing")
    selected = record("task-note", "▌ You")
    for screen in (link, selected):
        lines = [line.split("│", 1)[0] for line in screen.splitlines()]
        header = next(i for i, line in enumerate(lines) if f"{peer} · Relates to" in line)
        notes = next(i for i, line in enumerate(lines) if "Notes  1" in line)
        assert lines[header].index(peer) == 3 and not lines[notes - 1].strip(), screen
        wrapped = lines[header + 1:notes - 1]
        assert len(wrapped) >= 2 and all(line[2:].startswith("   ") for line in wrapped), screen
        assert " ".join(line[5:].strip() for line in wrapped) == peer_title, screen
        assert re.fullmatch(rf" [ ▌] You +{tui.AGE}", lines[notes + 1].rstrip()), screen
        assert [line[2:].rstrip() for line in lines[notes + 2:notes + 5]] == [
            "   " + text if text else "" for text in note.splitlines()
        ], screen
    session.click("Timeline")
    session.wait("Branch activity · logs hidden")
    record("task-timeline-note", "Check the north buoy")
    session.keys("i")
    record("task-timeline-note-details", "Recorded ", technical=True)


def render_size(binary, output, directory, stack, theme, width, height, observed):
    empty_cli = start_daemon(stack, str(binary), directory / "empty-registry", os.environ)
    daemon = stack.enter_context(ExitStack())
    cli, admin, fixture = tui.seed(str(binary), directory, daemon)
    tui.ready_search(admin, fixture)
    session = tui.Terminal(stack, directory, binary, cli[2])
    empty_project = Path(fixture["projects"]["HRB"])
    missing = empty_project.with_suffix(".missing")
    calm_cli = start_daemon(stack, str(binary), directory / "calm-registry", os.environ)
    unavailable_cli = start_daemon(stack, str(binary), directory / "unavailable-registry", os.environ)
    unavailable_admin = portal.Admin(unavailable_cli)
    unavailable_admin.call("project_add", project=str(empty_project), key="HRB")
    unreadable = []
    for name in UNREADABLE_PROJECTS:
        folder = directory / "unreadable" / name
        folder.mkdir(parents=True)
        unavailable_admin.call("project_add", project=str(folder), key=name[:3].upper())
        unreadable.append(folder)
    portal.Admin(calm_cli).call("project_add", project=str(empty_project), key="HRB")
    ids = fixture["ids"]["BCN"]
    project = fixture["projects"]["BCN"]
    root_id = ids["root"]
    session.resize(width, height)

    captured = set()

    def record(view, heading, hint="", *, technical=False, ansi=None, terminal=session):
        assert view not in captured, view
        captured.add(view)
        screen = capture(terminal, output, theme, view, width, height, heading, hint, observed, ansi,
                         attention_total=fixture["attention_total"])
        tui.check_capture(screen, fixture, width, technical=technical)
        if view == "project" and width == 80:
            assert "Verify the light sequence." in screen, screen
        if view in ("decision-answered", "decision-conflict"):
            owner = ids["milestone"] if view == "decision-answered" else root_id
            assert screen.splitlines()[-1].strip() == f"o open {owner} · h history · ←/Esc back · ? keys", screen
        check_browse_layout(view, screen, width, fixture)
        if view == "decision-toast":
            rows = tui.needs_rows(screen)
            assert rows and all(task != ids["decisions"][0] for task, _ in rows), screen
        if view == "unlink":
            lines = screen.splitlines()
            index = next(i for i, row in enumerate(lines) if "Remove this link?" in row)
            assert f"{ids['root']}  Relates to {ids['closed_flow']}" in lines[index + 2], screen
            assert "┌ Remove link" in lines[index - 1], screen
            assert lines[-1].strip() == "Enter remove link · Esc keep · ? keys", screen
        return screen

    record_loading(binary, directory, stack, theme, width, height, record)
    session.launch(theme=theme, port=empty_cli[2])
    session.wait("R register this directory")
    record("empty-workspace", "No projects yet")
    session.launch(theme=theme, port=calm_cli[2])
    record("needs-calm", "Nothing needs you right now")
    session.launch(theme=theme, port=unavailable_cli[2])
    session.wait("1 Needs you")
    moved = [folder.with_suffix(".missing") for folder in unreadable]
    for folder, target in zip(unreadable, moved):
        folder.rename(target)
    try:
        session.keys("r")
        session.wait("Unavailable projects: 3")
        screen = record("needs-unavailable", "Unavailable projects: 3")
        assert "! Unavailable projects: 3 · " in screen and "Cannot read" not in screen, screen
    finally:
        for folder, target in zip(unreadable, moved):
            target.rename(folder)
    session.launch(theme=theme)
    needs_you = record("needs-you", "Which lamp supplier")
    if width >= RAIL_MIN_WIDTH:
        for group in NEEDS_YOU_GROUPS:
            assert f"── {group} ──" in needs_you, (group, needs_you)
        assert "Nothing needs you" not in needs_you, needs_you
    session.keys("2")
    record("decisions", "oldest first")
    session.open_row(ids["many_options"])
    record("decision-card", "Options  25")
    session.keys("Down")
    session.wait("option 2 of 25")
    session.keys("Enter")
    record("decision-confirm", f"Record “Berth 2” for {ids['many_options']}?", "Ctrl+S record answer")
    session.keys("Escape")
    session.wait("option 2 of 25")
    session.keys("End")
    record("decision-scrolled", "Berth 25", "option 25 of 25")
    session.keys("w")
    session.wait("Written answer")
    session.type("Green, flashing every 4 seconds")
    record("decision-written", "Green, flashing every 4 seconds", "Ctrl+S record answer")
    session.keys("Escape")
    session.wait("Discard changes?")
    session.keys("Enter")
    session.wait("option 25 of 25")
    session.keys("Escape")
    session.decisions_ready()
    session.keys("v")
    record("decisions-answered", "newest answer first")
    session.open_row(ids["answered"])
    record("decision-answered", "Steel survives the salt spray.")
    session.launch(theme=theme)
    session.wait_row("▌", "Which lamp supplier")
    session.keys("?")
    record("keys", "Keys", "Esc close")
    session.keys("Escape")
    session.wait_row("▌", "Which lamp supplier")
    session.keys("P")
    record("project-picker", "All projects")
    session.keys(*tui.PICKER_LAST_ROW_KEYS)
    record("project-picker-register", "Register project…")
    session.keys("Escape")
    session.wait_row("▌", "Which lamp supplier")
    session.keys("Tab")
    atl = fixture["attention"]["ATL"]
    scoped = record("scoped-needs", f"[ATL ({atl})]", "Enter open")
    assert f"[ATL ({atl})]" in scoped.splitlines()[0] and f"1 Needs you ({atl})" in scoped.splitlines()[1], scoped
    session.keys("BTab")
    session.wait("1 Needs you")
    session.keys(":")
    record("commands", "Commands", "Esc")
    session.type("xzq-unmatched-command")
    record("commands-empty", "No matching commands")
    nested = Path(fixture["projects"]["ATL2"]) / "work" / "notes"
    nested.mkdir(parents=True)
    orphan = tui.unregistered_ledger(directory)
    session.launch(cwd=nested, theme=theme)
    subdirectory = record("start-subdirectory", f"[ATL2 ({fixture['attention']['ATL2']})]")
    assert "1 Needs you" in subdirectory.splitlines()[1], subdirectory
    session.launch(cwd=orphan / "inner", theme=theme)
    record("start-unregistered-root", "This folder is not registered. Press R to register it.")
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("/")
    record("search-empty", "Try a task ID")
    session.type("xzq-unmatched-search")
    no_results = "No matches for “xzq-unmatched-search”."
    screen = record("search-no-results", no_results)
    assert "Tab to the filters and choose" in screen, screen
    session.keys("Tab", "Tab", "Tab", "Left")
    screen = record("search-closed-hidden", "closed hidden")
    assert no_results in screen and "Tab to the filters and choose" in screen, screen
    session.keys("Right", "Right")
    screen = record("search-archived-shown", "archived shown")
    # The hint wraps inside the overlay at some widths, so its two parts are matched separately.
    assert no_results in screen and "Clear the type, status, field and tag" in screen and "filters; Ctrl+R resets them." in screen, screen
    session.keys("C-r")
    session.keys("Tab", "Tab", "Tab", "Tab", "Space", "Space", "Right", "Space", "Tab")
    record("search-two-types", "Type: Task, Milestone")
    session.keys("C-r", "C-u")
    session.type("foghorn")
    session.keys("Tab", "Tab", "Tab", "Right", "Right")
    session.wait_row("Retire the old foghorn", "Archived")
    record("search-archived-hit", "Retire the old foghorn")
    session.keys("C-r")
    session.keys("Escape")
    session.project_ready()
    tui.open_lantern_search(session, fixture)
    record("search", "/ lantern▏", "Enter open")
    session.keys("Escape")
    session.project_ready()
    session.keys("3")
    session.wait(tui.TIMELINE_ZONE)
    record("timeline", tui.TIMELINE_ZONE, ansi=tui.newest_day_capture(session, admin, project=project))
    session.keys("i")
    record("timeline-details", "Recorded ", technical=True)
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("3")
    session.ready(tui.TIMELINE_ZONE, loaded=lambda s: "▌" in s)
    session.keys("f")
    session.ready("Filters", tui.TIMELINE_FILTER_HINT)
    session.keys("Tab", "Tab", "Space")
    logs_focused = re.compile(r"▌\[x\] Logs")
    session.frame(logs_focused.search, "Missing focused Logs choice set to On")
    editor = record("timeline-filter-logs", "Filters", tui.TIMELINE_FILTER_HINT)
    assert logs_focused.search(editor), editor
    session.keys("C-s")
    summary = "logs on"
    session.ready(summary, loaded=lambda s: "Ctrl+S apply" not in s and "▌" in s)
    applied = record("timeline-filter-logs-applied", summary)
    assert summary in applied and "Ctrl+S apply" not in applied, applied

    session.launch(project=project, theme=theme)
    record("project", "Release the harbour beacon", "")
    def segment_selected(label):
        def selected():
            ansi = session.tm("capture-pane", "-p", "-e", "-N")
            for row in colors.cells(ansi):
                text = "".join(glyph for glyph, _ in row)
                if "Open  All  Archived" in text:
                    x = text.index(label, text.index("Open  All  Archived"))
                    return row[x][1]["underline"] and tui.loaded_project(tui.plain_capture(ansi))
            return False
        return selected

    session.keys("v")
    tui.poll(segment_selected("All"), session.screen)
    record("project-tasks-all", "Archived", "")
    session.keys("V")
    tui.poll(segment_selected("Open"), session.screen)
    session.filter_tasks("lantern")
    filtered = record("project-filter", "ancestors dimmed")
    assert re.search(r"\d+ match, ancestors dimmed", filtered.splitlines()[-1]), filtered
    session.keys("f")
    record("project-filter-edit", "Filters", "Ctrl+S apply filters")
    session.keys("Escape")
    session.gone("apply filters")
    session.ready("ancestors dimmed")
    session.keys("X")
    session.ready("Open", loaded=tui.loaded_project)
    session.keys("6")
    record("project-files", "Light characteristic chart")
    session.open_row("Light characteristic chart")
    details = "Location    https://example.test/charts/beacon"
    record("project-file-details", details)
    session.keys("Escape")
    session.ready("Light characteristic chart", loaded=lambda s: details not in s)
    session.keys("p", "4")
    session.ready("Open  All  Archived", loaded=lambda s: re.search(r" 1/\d+ *$", s.splitlines()[-1]))
    session.keys("f")
    session.wait("apply filters")
    session.keys("Right", "Right", "Right", "Tab", "Tab", "Right", "Right", "Right", "C-s")
    record("all-tasks", "ancestors dimmed", "")
    session.keys("5")
    record("all-flows", "4/8r")
    session.open_row(ids["wait_child"], task_row=True)
    record("flow-wait", "WAIT [")
    session.keys("Escape")
    session.wait_row(ids["paused"], "◇ Paused")
    session.open_row(ids["paused"], task_row=True)
    record("flow-paused", "CHECKPOINT: Pier sections 1-4 surveyed.")
    session.keys("Escape")
    session.wait_row(ids["paused"], "◇ Paused")
    for _ in range(4):
        session.keys("v")
    session.wait_row(ids["closed_flow"], "✓ Closed")
    record("flows-closed", "Closed")
    session.open_row(ids["closed_flow"], task_row=True)
    record("flow-closed", "OUTCOME: Fog signal tested and accepted.")
    session.keys("Escape")
    session.wait_row(ids["closed_flow"], "✓ Closed")
    session.keys("6")
    record("all-projects", "With open work")
    session.keys(*tui.PICKER_LAST_ROW_KEYS)
    record("all-projects-register", "Register project…")
    session.launch(project=empty_project, theme=theme)
    record("empty-project", "No tasks yet", "")
    admin.call("task_link", project=project, task=root_id, relation="relate",
               targets=[ids["closed_flow"]], author=tui.OWNER)
    admin.call("task_update", project=project, task=root_id, working_revision="abc123",
               pr_url="https://example.test/harbour/pull/9", author=tui.OWNER)
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("N")
    session.wait("New task in")
    record("new-task", "‹ Task ›")
    session.keys("Escape")
    session.gone("New task in")
    session.project_ready()
    session.open_row("Release the harbour beacon")
    record("task-work", "Next step")
    session.keys("i")
    metadata = record("task-metadata", "Technical details", technical=True)
    assert all(value in metadata for value in ("Updated:", "Git: abc123", "PR: https://example.test/harbour/pull/9")), metadata
    session.keys("i")
    session.wait("Next step")
    session.click("Decisions")
    record("task-decisions", "Which lamp supplier for berth 1?")
    session.click("Files")
    record("task-files", "Read-only here. Agents store and link files over MCP or the CLI.")
    session.open_row(fixture["artifacts"]["stored"]["name"])
    detail = record("artifact", "Revisions   2")
    current = admin.call("artifact_show", project=project, **fixture["artifacts"]["stored"])
    tui.check_file_detail(detail, current, width)
    session.keys("i")
    record("file-details", "sha256", technical=True)
    session.keys("Home")
    session.wait_row("▌", "sha256:")
    record("file-revision", "sha256:", technical=True)
    session.keys("Escape")
    session.ready("Read-only here. Agents store and link files over MCP or the CLI.",
                  loaded=lambda s: "Revisions   2" not in s)
    session.keys("Tab")
    record("task-log", "No log entries yet.")
    session.keys("L")
    record("log", "Append log entry", "Ctrl+S append log")
    session.keys("Escape")
    session.wait("No log entries yet.")
    admin.call("task_log", project=project, task=root_id, text="Checked the beacon light sequence.",
               author=portal.agent(0))
    record("task-log-populated", "Checked the beacon light sequence.")
    session.keys("Tab")
    record("task-flow", "3 of 8 rounds used, 1 in progress")
    session.keys("Tab")
    record("task-timeline", tui.TIMELINE_ZONE, ansi=tui.newest_day_capture(session, admin, project=project, task=root_id))
    session.keys("Tab")
    session.wait("Next step")

    session.keys("a")
    record("actions", "Archive branch")
    session.keys("x")
    record("archive", "Archive is not available yet:", "Esc cancel")
    session.keys("Escape")
    session.gone("Archive is not available yet:")
    session.keys("s")
    session.wait("was ◐ In progress")
    session.keys("Right", "Right", "Right")
    record("status", "Closed as")
    session.keys("Enter")
    session.wait("open decision")
    record("status-refused", f"Ori did not close {root_id}.", "Enter retry")
    session.keys("Escape")
    session.wait("Discard changes?")
    session.keys("Enter")
    session.gone("Discard changes?")
    session.keys("e")
    record("edit", "set when the task was created", "Ctrl+S save")
    session.keys("Escape")
    session.gone(f"Edit {root_id}")
    session.keys("a", "l")
    record("link", f"Link {root_id} to another task")
    session.keys("Escape")
    session.gone(f"Link {root_id} to another task")
    tui.select_link(session, ids["closed_flow"])
    session.keys("u")
    record("unlink", "Remove this link?")
    session.keys("Escape")
    session.gone("Remove this link?")
    session.keys("c")
    record("note", "Add note", "Ctrl+S add note")
    session.keys("Escape")
    session.gone("Add note to")
    session.keys("m")
    record("move", f"Move {root_id}")
    session.keys("Escape")
    session.gone(f"Move {root_id}")
    session.keys("n")
    record("new-subtask", f"Under {root_id}")
    session.keys("Escape")
    session.gone(f"Under {root_id}")
    session.keys("Escape")
    session.wait_row("Open", "All", "Archived")
    session.project_ready()
    session.keys("N")
    session.ready("‹ Task ›")
    session.keys("Escape")
    session.gone("New task in")
    session.keys("V")
    session.open_row("Retire the old foghorn")
    session.wait_row("Work", "Decisions", "Files", "Timeline")
    session.keys("a")
    session.wait("Restore branch")
    session.keys("R")
    record("restore", "It returns as Planned.", "Ctrl+S restore branch")
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("p", "R")
    record("register", "Register project", "Ctrl+S register")
    session.keys("C-u")
    session.type("nonexistent-folder")
    session.keys("C-s")
    record("register-refused", "Give the absolute path of an existing directory.", "Ctrl+S register")
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.filter_tasks(ids["pass_child"])
    session.wait_row("▌", ids["pass_child"], "Calibrate the lens")
    session.keys("Enter")
    session.wait_row("Work", "Decisions", "Files", "Flow", "Timeline")
    session.keys("BTab")
    session.ready("Branch activity · logs hidden", loaded=lambda s: "▌" in s)
    session.keys("BTab")
    record("flow-below", f"Budget shared with {root_id}")

    title = f"Verify task writes {theme} {width}"
    description = "Verify the captured edit and move."
    draft = admin.add(project, "task", title, tui.OWNER, desc=description)
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.filter_tasks(draft)
    session.wait_row(f"· {draft}", "X clear")
    session.wait_row("▌", draft, title)
    session.keys("Enter")
    session.wait(description)
    session.keys("e")
    session.wait(f"Edit {draft}")
    session.keys("C-u")
    session.type("The owner's draft")
    saved_title = "A second writer"
    session.wait("The owner's draft")
    admin.call("task_update", project=project, task=draft, title=saved_title,
               author={"kind": "agent", "agent": "tide-planner", "session": "render-tui"})
    session.wait("Your draft is kept.")
    session.keys("C-s")
    record("edit-conflict", "Now saved", "Ctrl+O save mine")
    session.keys("C-r")
    session.wait("Loaded the saved version.")
    session.keys("Escape")
    session.gone(f"Edit {draft}")
    session.keys("m")
    session.wait(f"Move {draft}")
    for _ in range(6):
        if f"‹ {empty_project.name} ›" in session.screen():
            break
        session.keys("Right")
    session.wait(f"‹ {empty_project.name} ›")
    session.wait("Moving to another project")
    session.keys("C-s")
    result = record("move-result", "IDs changed because the task left", "Enter open")
    mapping = next(line for line in result.splitlines() if draft in line and "→" in line and saved_title in line)
    moved_id = mapping.split("→", 1)[1].split()[0]
    returned = admin.call("task_move", project=str(empty_project), task=moved_id,
                          to_project=project, root=True, author=tui.OWNER)
    admin.call("task_archive", project=project, task=returned["id"],
               archive_disposition="cancelled", author=tui.OWNER)
    session.launch(theme=theme)
    session.wait_row("▌", "Which lamp supplier")
    empty_project.rename(missing)
    try:
        session.keys("r")
        record("project-read-error", "could not be read:")
    finally:
        missing.rename(empty_project)
    session.keys("r")
    decision = ids["decisions"][0]
    session.ready("Which lamp supplier", loaded=lambda s: "could not be read:" not in s)
    session.open_row(decision, task_row=True)
    session.wait_row("▌", "Northlight")
    session.keys("Enter")
    session.wait("Record “Northlight”")
    session.keys("C-s")
    record("decision-toast", "Needs you", "✓ Recorded")
    admin.call("task_reopen", project=project, task=decision, reason="Restore the capture fixture.", author=tui.OWNER)

    def reopened(screen):
        return any(task == decision and "Which lamp supplier" in row for task, row in tui.needs_rows(screen))

    session.frame(reopened, f"Missing reopened {decision}")
    session.open_row(decision, task_row=True)
    session.wait_row("▌", "Northlight")
    session.keys("Down")
    session.wait("option 2 of 2")
    session.keys("Enter")
    session.wait("Record “Harbourlamp”")
    admin.call("task_answer", project=project, task=decision, answer=1,
               reason="Supplier confirmed.", author=portal.agent(0))
    session.keys("C-s")
    record("decision-conflict", "Your answer was not recorded.")
    admin.call("task_reopen", project=project, task=decision, reason="Restore the capture fixture.", author=tui.OWNER)
    session.launch(theme=theme)
    session.frame(reopened, f"Missing reopened {decision}")
    daemon.close()
    record("offline", "Ori daemon is not reachable.")
    daemon = stack.enter_context(ExitStack())
    tui.restart_same_port(cli[0], cli[2], directory / "registry", daemon)
    session.frame(lambda s: reopened(s) and "Ori daemon is not reachable." not in s,
                  "Needs you did not reconnect")
    session.open_row(decision, task_row=True)
    session.wait_row("▌", "Northlight")
    session.keys("h")
    reviewer = portal.agent(0)["agent"]

    def decision_rows(screen):
        lines = screen.splitlines()
        return (any("You" in line and "reopened the decision" in line for line in lines)
                and any(reviewer in line and "answered" in line for line in lines))

    session.frame(decision_rows, "Missing decision history actors")
    history = record("decision-history", "reopened the decision")
    assert decision_rows(history), history
    assert f"History · {decision}" in history and history.count(decision) == 1, history
    assert history.splitlines()[-1].strip().split("  ")[0] == "→/Enter open · i info · ↑↓ move · ←/Esc back · ? keys", history

    session.keys("i")
    record("decision-history-details", "Technical details", technical=True)
    owner = tui.OWNER
    title = "Check the signal"
    task = admin.add(project, "task", title, owner)
    scope = dict(project=project, task=task, author=owner)
    admin.call("task_update", **scope, status="in-progress", reason="Begin checks.")
    admin.call("flow_start", **scope)
    admin.call("flow_budget_adopt", **scope, used=0, cap=2)
    admin.call("flow_pass_reserve", **scope, key="signal", assignment="Check flash timing.")
    admin.call("flow_pass_finish", **scope, key="signal", outcome="Timing verified.")
    admin.call("flow_await", **scope, wait_key="pilot", reason="Confirm visibility.")

    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("3")
    verbs = ("set a budget on", "started pass signal on", "finished pass signal on",
             "are waiting for a reply on")
    session.ready(tui.TIMELINE_ZONE, loaded=lambda s: all(verb in s for verb in verbs))
    flow = record("timeline-flow", tui.TIMELINE_ZONE)
    for verb in verbs:
        assert tui.timeline_row("You", verb, task).search(flow), flow

    session.launch(project=project, theme=theme)
    session.project_ready()
    session.filter_tasks(task)
    session.wait_row("▌", task, title)
    session.keys("Enter")
    session.wait_row("Work", "Decisions", "Files", "Flow", "Timeline")
    session.keys("End")
    actions = ("are waiting for a reply", "○ Planned → ◐ In progress", "started pass signal", "finished pass signal")

    def work_history(screen):
        return all(any("You" in line and action in line for line in screen.splitlines())
                   for action in actions)

    session.frame(work_history, "Missing Work history transition or pass rows")
    work = record("task-history-status", "History")
    assert work_history(work), work
    record_work(session, admin, project, theme, record)
    record_tags(binary, directory, stack, session, record, theme, width)
    record_paging(binary, directory, stack, theme, width, height, record)
    session.finish()
    return captured


EXPECTED_VIEWS = {
    "actions", "all-flows", "all-projects", "all-projects-register", "all-tasks", "archive", "artifact",
    "commands", "commands-empty", "decision-answered", "decision-card", "decision-confirm",
    "decision-conflict", "decision-history", "decision-history-details", "decision-scrolled",
    "decision-toast", "decision-written", "decisions", "decisions-answered", "edit", "edit-conflict",
    "empty-project", "empty-workspace", "file-details", "file-revision", "flow-below", "flow-closed", "flow-paused",
    "flow-wait", "flows-closed", "keys", "link", "loading", "log", "move", "move-result", "needs-calm",
    "needs-unavailable", "needs-you", "new-subtask", "new-task", "note", "offline", "paged-inspector",
    "paged-list", "paged-list-loading", "paged-tree-loading", "project", "project-file-details",
    "project-files", "project-filter", "project-filter-edit", "project-picker", "project-picker-register",
    "project-read-error", "project-tasks-all", "register", "register-refused", "restore", "scoped-needs",
    "search", "search-archived-hit", "search-archived-shown", "search-closed-hidden", "search-empty",
    "search-no-results", "search-two-types", "start-subdirectory", "start-unregistered-root", "status",
    "status-refused", "tags-edit", "tags-filter", "tags-inspector", "tags-preview", "tags-preview-none",
    "tags-preview-sixteen", "tags-search", "task-decisions", "task-files", "task-flow",
    "task-history-status", "task-link", "task-log", "task-log-populated", "task-metadata", "task-note",
    "task-timeline", "task-timeline-note", "task-timeline-note-details", "task-work",
    "timeline", "timeline-details", "timeline-filter-logs", "timeline-filter-logs-applied",
    "timeline-flow", "unlink",
}


def run(binary, output):
    for theme in tui.THEMES:
        observed = {}
        for width, height in tui.SIZES:
            with tempfile.TemporaryDirectory(prefix="ot-render-") as tmp, ExitStack() as stack:
                views = render_size(binary, output, Path(tmp).resolve(), stack, theme, width, height, observed)
                assert views == EXPECTED_VIEWS, (theme, width, views ^ EXPECTED_VIEWS)
                print(f"{theme} {width}×{height}: {len(views)} states", flush=True)
        if theme != "terminal":
            colors.check_observed_pairs(theme, observed)
            print(f"{theme}: {len(observed)} role pairs match the S1 ratios", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ori", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    run(args.ori.resolve(strict=True), args.output)
