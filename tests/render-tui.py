"""Capture real terminal cells, their SGR styles and palette-specific visual renders."""
import argparse
from contextlib import ExitStack
from io import StringIO
import os
import re
from pathlib import Path
import runpy
import shutil
import subprocess
import tempfile

from rich.console import Console
from rich.terminal_theme import TerminalTheme
from rich.text import Text

tui = runpy.run_path(str(Path(__file__).with_name("check-tui.py")))
colors = runpy.run_path(str(Path(__file__).with_name("check-tui-colors.py")))
BASE16 = [(0,0,0),(205,49,49),(13,188,121),(229,229,16),(36,114,200),(188,63,188),(17,168,205),(229,229,229),
          (102,102,102),(241,76,76),(35,209,139),(245,245,67),(59,142,234),(214,112,214),(41,184,219),(255,255,255)]
PALETTES = {
    "dark": TerminalTheme((24,24,30), (220,222,228), BASE16[:8], BASE16[8:]),
    "light": TerminalTheme((255,255,255), (24,24,30), BASE16[:8], BASE16[8:]),
}


def capture(terminal, output, theme, view, width, height, heading, hint=""):
    stem = f"{theme}-{width}x{height}-{view}"
    loaded = {
        "project-picker": tui["project_picker"],
        "decisions-answered": lambda screen: "▌" in screen,
        "all-flows": lambda screen: "All flows  Active" in screen,
        "offline": lambda screen: "Showing data from" in screen,
        "project": lambda screen: tui["loaded_project"](screen) and "Next: Verify the light sequence." in screen,
        "empty-project": lambda screen: "Loading…" not in screen.splitlines()[-1],
        "all-tasks": lambda screen: "Waiting for the replacement motor." in screen and "blocked " in screen,
        "decision-toast": lambda screen: "Needs you 15" in screen.splitlines()[0] and "14 decisions ·" in screen,
    }.get(view)
    ansi = terminal.decisions_ready() if view == "decisions" else terminal.ready(heading, hint, loaded=loaded)
    assert theme == "terminal" or "38;2;" in ansi, f"{stem}: tmux did not keep RGB colours"
    screen = tui["plain_capture"](ansi)
    assert "You is" not in screen, screen
    if view in ("task-history-status", "decision-history"):
        colors["check_layout"](view, colors["cells"](ansi), width, theme)
    if width == 160 and view in ("task-work", "unlink", "task-history-status"):
        rows = [match for line in screen.splitlines()
                if (match := re.search(r"│[ ▌](\S+) +(just now|\d+[mhd] ago) +\S", line))]
        assert rows, screen
        actors = {row[1] for row in rows}
        assert all(not actor.endswith("…") or len(actor) >= 9 for actor in actors), actors
        assert len({row.start(2) for row in rows}) == 1, screen
        if view != "task-history-status":
            assert len({actor for actor in actors if actor.startswith("harbour-")}) == 1, actors
            for verb in ("started", "finished"):
                assert f"{verb} pass round-3" in screen, screen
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
            subprocess.run([renderer, "--output", str(svg.with_suffix(".png")), str(svg)], check=True)
    return screen


def render_size(binary, output, directory, stack, theme, width, height):
    empty_cli = tui["start_daemon"](stack, str(binary), directory / "empty-registry", os.environ)
    daemon = stack.enter_context(ExitStack())
    cli, admin, fixture = tui["seed"](str(binary), directory, daemon)
    tui["ready_search"](admin, fixture)
    session = tui["Terminal"](stack, directory, binary, cli[2])
    empty_project = Path(fixture["projects"]["HRB"])
    missing = empty_project.with_suffix(".missing")
    calm_cli = tui["start_daemon"](stack, str(binary), directory / "calm-registry", os.environ)
    tui["portal"]["Admin"](int(calm_cli[2])).call("project_add", project=str(empty_project), key="HRB")
    ids = fixture["ids"]["BCN"]
    project = fixture["projects"]["BCN"]
    root_id = ids["root"]
    session.resize(width, height)

    def record(view, heading, hint="", *, technical=False):
        screen = capture(session, output, theme, view, width, height, heading, hint)
        tui["check_capture"](screen, fixture, width, technical=technical)
        if view == "project" and width == 80:
            assert "Next: Verify the light sequence.  11 decisions open in this branch" in screen, screen
        if view in ("decision-answered", "decision-conflict"):
            owner = ids["milestone"] if view == "decision-answered" else root_id
            assert screen.splitlines()[-1].strip() == f"h history · o open {owner} · esc back · ? keys", screen
        if view == "all-tasks":
            for chip in ("◐ In progress", "■ Blocked"):
                assert any(line[width - 15:].rstrip() == chip for line in screen.splitlines()), screen
        if width == 160 and view in ("needs-you", "project"):
            rail = screen.splitlines()[2:-1]  # Exclude the top bar, full-width rule and footer.
            assert rail and all(line[119:120] == "│" and len(line.rstrip()) <= 158 for line in rail), screen
            heading = "3 Timeline" if view == "needs-you" else "Waiting for your answer"
            assert any(heading in line and len(line.rstrip()) == 158 for line in rail), screen
        if view == "decision-toast":
            rows = tui["needs_rows"](screen)
            assert rows and all(task != ids["decisions"][0] for task, _ in rows), screen
        if view == "unlink":
            lines = screen.splitlines()
            index = next(i for i, row in enumerate(lines) if "Remove this link?" in row)
            assert "▌Relates to " + ids["closed_flow"] in lines[index - 1], screen
            assert lines[-1].strip() == "enter remove link · esc keep · ? keys", screen
        return screen

    session.launch(theme=theme, port=empty_cli[2])
    session.wait("R register this directory")
    record("empty-workspace", "No projects yet")
    session.launch(theme=theme, port=calm_cli[2])
    record("needs-calm", "Nothing needs you right now")
    session.launch(theme=theme)
    record("needs-you", "Which lamp supplier")
    session.keys("2")
    record("decisions", "oldest first")
    session.click(ids["many_options"])
    record("decision-card", "Options  25")
    session.keys("Down")
    session.wait("option 2 of 25")
    session.keys("Enter")
    record("decision-confirm", f"Record “Berth 2” for {ids['many_options']}?", "enter record answer")
    session.keys("Escape")
    session.wait("option 2 of 25")
    session.keys("End")
    record("decision-scrolled", "Berth 25", "option 25 of 25")
    session.keys("w")
    session.wait("Written answer")
    session.type("Green, flashing every 4 seconds")
    record("decision-written", "Green, flashing every 4 seconds", "ctrl-s record answer")
    session.keys("Escape")
    session.wait("Discard changes?")
    session.keys("Enter")
    session.wait("option 25 of 25")
    session.keys("Escape")
    session.decisions_ready()
    session.keys("Tab")
    record("decisions-answered", "newest answer first")
    session.click(ids["answered"])
    record("decision-answered", "Steel survives the salt spray.")
    session.launch(theme=theme)
    session.wait_row("▌", "Which lamp supplier")
    session.keys("?")
    record("keys", "Keys", "esc close")
    session.keys("Escape")
    session.wait_row("▌", "Which lamp supplier")
    session.keys("p")
    record("project-picker", "All projects")
    session.keys("Escape")
    session.wait_row("▌", "Which lamp supplier")
    session.launch(project=project, theme=theme)
    session.project_ready()
    tui["open_lantern_search"](session, fixture)
    record("search", "/ lantern▏", "enter open")
    session.keys("Escape")
    session.project_ready()
    session.keys("3")
    session.wait(tui["TIMELINE_FILTER"])
    record("timeline", "Today")
    session.keys("i")
    record("timeline-details", "Recorded ", technical=True)
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("3")
    session.ready(tui["TIMELINE_FILTER"], loaded=lambda s: "▌" in s)
    session.keys("f")
    session.ready("Filter events", tui["TIMELINE_FILTER_HINT"])
    session.keys(*(["Tab"] * 6), "Space")
    logs_focused = re.compile(r"▌\[x\] Logs")
    session.frame(logs_focused.search, "Missing focused Logs choice set to On")
    editor = record("timeline-filter-logs", "Filter events", tui["TIMELINE_FILTER_HINT"])
    assert logs_focused.search(editor), editor
    session.keys("C-s")
    summary = "Showing status, notes, decisions, files, flows, structure  logs on"
    session.ready(summary, loaded=lambda s: "Filter events" not in s and "▌" in s)
    applied = record("timeline-filter-logs-applied", summary)
    assert summary in applied and "Filter events" not in applied, applied

    session.launch(project=project, theme=theme)
    record("project", "Release the harbour beacon", "v next segment")
    def segment_selected(label):
        def selected():
            ansi = session.tm("capture-pane", "-p", "-e", "-N")
            for row in colors["cells"](ansi):
                text = "".join(glyph for glyph, _ in row)
                if "Open  All  Archived" in text:
                    x = text.index(label, text.index("Open  All  Archived"))
                    return row[x][1]["underline"] and tui["loaded_project"](tui["plain_capture"](ansi))
            return False
        return selected

    session.keys("v")
    tui["poll"](segment_selected("All"), session.screen)
    record("project-tasks-all", "Archived", "v next segment")
    session.keys("V")
    tui["poll"](segment_selected("Open"), session.screen)
    session.keys("f")
    session.wait("Filter ▏")
    session.type("lantern")
    session.keys("Enter")
    filtered = record("project-filter", "ancestors dimmed")
    assert re.search(r"\d+ match, ancestors dimmed", filtered.splitlines()[-1]), filtered
    session.keys("f")
    record("project-filter-edit", "Filter lantern▏", "enter apply")
    session.keys("Escape")
    session.gone("Filter lantern▏")
    session.ready("ancestors dimmed")
    session.keys("x")
    session.ready("Open", loaded=tui["loaded_project"])
    session.keys("BTab")
    record("project-files", "Light characteristic chart")
    session.click("Light characteristic chart")
    details = "Location    https://example.test/charts/beacon"
    record("project-file-details", details)
    session.keys("Escape")
    session.ready("Light characteristic chart", loaded=lambda s: details not in s)
    session.keys("4")
    session.ready("All tasks  Open", " shown")
    session.keys("f")
    session.wait("apply filters")
    session.keys("Right", "Right", "Right", "Tab", "Right", "Right", "Right", "C-s")
    record("all-tasks", "ancestors dimmed", "")
    session.keys("5")
    record("all-flows", "Flow running")
    session.keys("6")
    record("all-projects", "With open work")
    session.launch(project=empty_project, theme=theme)
    record("empty-project", "No tasks yet", "")
    admin.call("task_link", project=project, task=root_id, relation="relate",
               targets=[ids["closed_flow"]], author=tui["OWNER"])
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("N")
    session.wait("New task in")
    record("new-task", "‹ Task ›")
    session.keys("Escape")
    session.gone("New task in")
    session.project_ready()
    session.click("Release the harbour beacon")
    record("task-work", "Next step")
    session.click("Files")
    record("task-files", "Read-only here. Agents store and link files over MCP or the CLI.")
    session.click(fixture["artifacts"]["stored"]["name"])
    record("artifact", "Revisions   2")
    session.keys("i")
    record("file-details", "sha256", technical=True)
    session.keys("Escape")
    session.ready("Read-only here. Agents store and link files over MCP or the CLI.",
                  loaded=lambda s: "sha256" not in s)
    session.keys("Tab")
    record("task-log", "No log entries yet.")
    session.keys("Tab")
    record("task-flow", "3 of 8 rounds used, 1 in progress")
    session.keys("Tab")
    record("task-timeline", "Today")
    session.keys("Tab")
    session.wait("Next step")

    session.keys("a")
    record("actions", "Archive branch")
    session.keys("x")
    record("archive", "Archive is not available yet:", "esc cancel")
    session.keys("Escape")
    session.gone("Archive is not available yet:")
    session.keys("s")
    session.wait("was ◐ In progress")
    session.keys("Right", "Right", "Right")
    record("status", "Closed as")
    session.keys("Enter")
    session.wait("open decision")
    record("status-refused", f"Ori did not close {root_id}.", "enter retry")
    session.keys("Escape")
    session.wait("Discard changes?")
    session.keys("Enter")
    session.gone("Discard changes?")
    session.keys("e")
    record("edit", "set when the task was created", "ctrl-s save")
    session.keys("Escape")
    session.gone(f"Edit {root_id}")
    session.keys("k")
    record("link", f"Link {root_id} to another task")
    session.keys("Escape")
    session.gone(f"Link {root_id} to another task")
    tui["select_link"](session, ids["closed_flow"])
    session.keys("x")
    record("unlink", "Remove this link?")
    session.keys("Escape")
    session.gone("Remove this link?")
    session.keys("c")
    record("note", "Add note", "ctrl-s add note")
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
    session.keys("X")
    session.click("Retire the old foghorn")
    session.wait_row("Work", "Decisions", "Files", "Timeline")
    session.keys("a")
    session.wait("Restore branch")
    session.keys("R")
    record("restore", "It returns as Planned.", "ctrl-s restore branch")
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("R")
    record("register", "Register a project", "ctrl-s register")
    session.keys("C-u")
    session.type("nonexistent-folder")
    session.keys("C-s")
    record("register-refused", "Give the absolute path of an existing directory.", "ctrl-s register")
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("f")
    session.wait("Filter ▏")
    session.type(ids["pass_child"])
    session.keys("Enter")
    session.wait_row("▌", ids["pass_child"], "Calibrate the lens")
    session.keys("Enter")
    session.wait_row("Work", "Decisions", "Files", "Flow", "Timeline")
    session.keys("BTab")
    session.ready("Branch activity · logs hidden", loaded=lambda s: "▌" in s)
    session.keys("BTab")
    record("flow-below", f"Budget  shared with {root_id}")

    title = f"Verify task writes {theme} {width}"
    description = "Verify the captured edit and move."
    draft = admin.add(project, "task", title, tui["OWNER"], desc=description)
    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("f")
    session.wait("Filter ▏")
    session.type(draft)
    session.keys("Enter")
    session.wait_row(f"Filter {draft}", "x clear")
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
    record("edit-conflict", "Now saved", "ctrl-o save mine")
    session.keys("C-r")
    session.wait("Loaded the saved version.")
    session.keys("Escape")
    session.gone(f"Edit {draft}")
    session.keys("m")
    session.wait(f"Move {draft}")
    session.keys("Right")
    session.wait(f"‹ {empty_project.name} ›")
    session.wait("Moving to another project")
    session.keys("C-s")
    result = record("move-result", "IDs changed because the task left", "enter open")
    mapping = next(line for line in result.splitlines() if draft in line and "→" in line and saved_title in line)
    moved_id = mapping.split("→", 1)[1].split()[0]
    returned = admin.call("task_move", project=str(empty_project), task=moved_id,
                          to_project=project, root=True, author=tui["OWNER"])
    admin.call("task_archive", project=project, task=returned["id"],
               archive_disposition="cancelled", author=tui["OWNER"])
    session.launch(theme=theme)
    session.wait_row("▌", "Which lamp supplier")
    empty_project.rename(missing)
    try:
        session.keys("r")
        record("project-read-error", "Cannot read the project folder")
    finally:
        missing.rename(empty_project)
    session.keys("r")
    decision = ids["decisions"][0]
    session.ready("Which lamp supplier", loaded=lambda s: "Cannot read the project folder" not in s)
    session.click(decision, task_row=True)
    session.wait_row("▌", "Northlight")
    session.keys("Enter")
    session.wait("Record “Northlight”")
    session.keys("Enter")
    record("decision-toast", "Needs you", "✓ Recorded")
    admin.call("task_reopen", project=project, task=decision, reason="Restore the capture fixture.", author=tui["OWNER"])

    def reopened(screen):
        return any(task == decision and "Which lamp supplier" in row for task, row in tui["needs_rows"](screen))

    session.frame(reopened, f"Missing reopened {decision}")
    session.click(decision, task_row=True)
    session.wait_row("▌", "Northlight")
    session.keys("Down")
    session.wait("option 2 of 2")
    session.keys("Enter")
    session.wait("Record “Harbourlamp”")
    admin.call("task_answer", project=project, task=decision, answer=1,
               reason="Supplier confirmed.", author=tui["portal"]["agent"](0))
    session.keys("Enter")
    record("decision-conflict", "Your answer was not recorded.")
    admin.call("task_reopen", project=project, task=decision, reason="Restore the capture fixture.", author=tui["OWNER"])
    session.launch(theme=theme)
    session.frame(reopened, f"Missing reopened {decision}")
    daemon.close()
    record("offline", "Ori daemon is not reachable.")
    daemon = stack.enter_context(ExitStack())
    tui["restart_same_port"](cli[0], cli[2], directory / "registry", daemon)
    session.frame(lambda s: reopened(s) and "Ori daemon is not reachable." not in s,
                  "Needs you did not reconnect")
    session.click(decision, task_row=True)
    session.wait_row("▌", "Northlight")
    session.keys("h")
    reviewer = tui["portal"]["agent"](0)["agent"]

    def decision_rows(screen):
        lines = screen.splitlines()
        return (any("You" in line and "reopened the decision" in line for line in lines)
                and any(reviewer in line and "answered" in line for line in lines))

    session.frame(decision_rows, "Missing decision history actors")
    history = record("decision-history", "reopened the decision")
    assert decision_rows(history), history
    assert f"History · {decision}" in history and history.count(decision) == 1, history
    assert history.splitlines()[-1].strip().split("  ")[0] == "enter view event · i details · ↑↓ move · esc back · ? keys", history

    session.keys("i")
    record("decision-history-details", "Technical details", technical=True)
    owner = tui["OWNER"]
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
    session.ready(tui["TIMELINE_FILTER"], loaded=lambda s: all(verb in s for verb in verbs))
    flow = record("timeline-flow", tui["TIMELINE_FILTER"])
    for verb in verbs:
        assert f"You {verb} {task}" in flow, flow

    session.launch(project=project, theme=theme)
    session.project_ready()
    session.keys("f")
    session.ready("Filter ▏")
    session.type(task)
    session.keys("Enter")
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
    session.finish()


def run(binary, output):
    for theme in tui["THEMES"]:
        for width, height in tui["SIZES"]:
            with tempfile.TemporaryDirectory(prefix="ot-render-") as tmp, ExitStack() as stack:
                render_size(binary, output, Path(tmp).resolve(), stack, theme, width, height)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ori", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    run(args.ori.resolve(strict=True), args.output)
