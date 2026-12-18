"""Check the TUI palette roles, their contrast and terminal restoration through a private tmux server."""
from contextlib import ExitStack
from pathlib import Path
import re
import runpy
import subprocess
import sys
import os
import socket
import tempfile

SIZES = ((80, 24), (120, 40), (160, 40))
MINIMUM_TEXT_CONTRAST = 4.5
MINIMUM_INDICATOR_CONTRAST = 3.0
RATIO_TOLERANCE = 0.005
ANSI_SLOTS = 16
FAINT_GLYPHS = frozenset("─│└░")
SELECTION_BAR = "▌"
DECISION_SELECTION_VIEWS = ("decisions", "decision")
T4_LISTS = {"tree", "all-tasks", "all-flows", "all-projects", "project-files", "tree-filter"}
SELECTABLE_VIEWS = T4_LISTS | {"needs", "actions", "projects", "timeline", "timeline-details", "task-files", "search", *DECISION_SELECTION_VIEWS}
INPUT_VIEWS = {"form", "register", "status", "status-refused", "edit", "link", "decision-confirm", "timeline-filter", "decision-written"}
OLD_VALUES = ("220;233;250", "34;64;106", "48;5;25")

FOREGROUND_ROLES = ("text", "muted", "faint", "accent", "selection text", "success", "failure", "attention", "needs")
BACKGROUND_ROLES = ("canvas", "surface", "selection")
PALETTES = {
    "light": {
        "canvas": (245, 245, 245), "surface": (232, 232, 232), "text": (36, 41, 47), "muted": (102, 105, 108),
        "faint": (203, 204, 205), "accent": (28, 100, 200), "selection": (164, 205, 251),
        "selection text": (0, 0, 46), "success": (24, 120, 52), "failure": (164, 14, 38),
        "attention": (138, 97, 19), "needs": (123, 75, 211),
    },
    "dark": {
        "canvas": (31, 31, 31), "surface": (42, 42, 42), "text": (238, 238, 238), "muted": (155, 155, 155),
        "faint": (72, 72, 72), "accent": (99, 168, 248), "selection": (99, 168, 248),
        "selection text": (0, 0, 46), "success": (63, 185, 80), "failure": (255, 123, 114),
        "attention": (196, 167, 103), "needs": (188, 140, 255),
    },
}
# Design 2.2: (foreground role, background role) -> ratio.
DESIGN_RATIOS = {
    "light": {
        ("text", "canvas"): 13.44, ("text", "surface"): 11.96, ("muted", "canvas"): 5.07, ("muted", "surface"): 4.51,
        ("accent", "canvas"): 5.20, ("accent", "surface"): 4.62, ("selection text", "selection"): 12.22,
        ("success", "canvas"): 5.10, ("success", "surface"): 4.54, ("failure", "canvas"): 7.22,
        ("failure", "surface"): 6.42, ("attention", "canvas"): 5.07, ("attention", "surface"): 4.51,
        ("needs", "canvas"): 5.08, ("needs", "surface"): 4.52, ("faint", "canvas"): 1.48,
    },
    "dark": {
        ("text", "canvas"): 14.21, ("text", "surface"): 12.37, ("muted", "canvas"): 5.93, ("muted", "surface"): 5.16,
        ("accent", "canvas"): 6.66, ("accent", "surface"): 5.80, ("selection text", "selection"): 8.16,
        ("success", "canvas"): 6.49, ("success", "surface"): 5.65, ("failure", "canvas"): 6.54,
        ("failure", "surface"): 5.69, ("attention", "canvas"): 7.12, ("attention", "surface"): 6.20,
        ("needs", "canvas"): 6.54, ("needs", "surface"): 5.70, ("faint", "canvas"): 1.80,
    },
}
# Pairs emitted by these routes. The role unit tests exercise the full table.
REQUIRED_PAIRS = (
    ("text", "canvas"), ("muted", "canvas"), ("accent", "canvas"), ("failure", "canvas"), ("success", "canvas"),
    ("attention", "canvas"), ("needs", "canvas"), ("text", "surface"), ("accent", "surface"),
    ("muted", "surface"),
    ("selection text", "selection"), ("faint", "canvas"),
)

SGR = re.compile(r"\x1b\[([0-9;:]*)m")
OTHER = re.compile(r"\x1b(\[[0-9;?]*[A-Za-z]|\][^\x07\x1b]*(\x07|\x1b\\))")


def cells(capture):
    """Parse an `-e` capture into rows of (glyph, style); SGR state carries across lines."""
    state = {"fg": None, "bg": None, "bold": False, "dim": False, "underline": False, "reverse": False}
    rows = []
    for line in capture.splitlines():
        row, i = [], 0
        while i < len(line):
            if match := SGR.match(line, i):
                codes = [int(v) if v else 0 for v in re.split("[;:]", match[1])] or [0]
                j = 0
                while j < len(codes):
                    code = codes[j]
                    if code == 0:
                        state.update(fg=None, bg=None, bold=False, dim=False, underline=False, reverse=False)
                    elif code in (1, 2, 4, 7):
                        state[{1: "bold", 2: "dim", 4: "underline", 7: "reverse"}[code]] = True
                    elif code == 22:
                        state.update(bold=False, dim=False)
                    elif code in (24, 27):
                        state[{24: "underline", 27: "reverse"}[code]] = False
                    elif code in (39, 49):
                        state["fg" if code == 39 else "bg"] = None
                    elif 30 <= code <= 37 or 90 <= code <= 97:
                        state["fg"] = code - 30 if code < 90 else code - 82
                    elif 40 <= code <= 47 or 100 <= code <= 107:
                        state["bg"] = code - 40 if code < 100 else code - 92
                    elif code in (38, 48):
                        key = "fg" if code == 38 else "bg"
                        if codes[j + 1] == 2:
                            state[key] = tuple(codes[j + 2:j + 5])
                            j += 4
                        else:
                            state[key] = codes[j + 2]
                            j += 2
                    j += 1
                i = match.end()
            elif match := OTHER.match(line, i):
                i = match.end()
            else:
                row.append((line[i], dict(state)))
                i += 1
        rows.append(row)
    return rows


def check_decision_segments(grid, where, accent=None):
    for line in grid:
        text = "".join(glyph for glyph, _ in line)
        if "oldest first" in text:
            for label in ("Open", "Answered", "All"):
                column = text.index(label, text.index("Decisions"))
                for _, style in line[column:column + len(label)]:
                    assert style["bold"] == (label == "Open"), (where, label, style)
                    assert style["underline"] == (label == "Open"), (where, label, style)
                    if label == "Open" and accent is not None:
                        assert style["fg"] == accent, (where, style)
            return
    raise AssertionError(f"{where}: missing Decisions segments")


def luminance(rgb):
    def linear(channel):
        c = channel / 255
        return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4
    r, g, b = map(linear, rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast(a, b):
    high, low = sorted((luminance(a), luminance(b)), reverse=True)
    return (high + 0.05) / (low + 0.05)


def role(palette, roles, rgb, where):
    names = [name for name in roles if palette[name] == rgb]
    assert names, f"{where}: colour {rgb} is not a palette role"
    return names[0]


def check_layout(view, grid, width, theme):
    lines = ["".join(ch for ch, _ in row) for row in grid]
    palette = PALETTES.get(theme)

    def check_role(y, x, length, role):
        styles = [style for _, style in grid[y][x:x + length]]
        assert len(styles) == length
        for style in styles:
            if palette:
                assert style["fg"] == palette[role], (view, lines[y], x, role, style)
            elif role in ("muted", "faint"):
                assert style["dim"], (view, lines[y], role, style)
            elif role == "success":
                assert style["fg"] == 2, (view, lines[y], style)
            else:
                assert style["bold"], (view, lines[y], style)

    if view == "task-history-status":
        y = next(i for i, line in enumerate(lines) if "○ Planned → ◐ In progress" in line)
        for label, role in (("You", "text"), ("○ Planned →", "muted"), ("◐ In progress", "accent")):
            check_role(y, lines[y].index(label), len(label), role)
        assert grid[y][lines[y].index("You")][1]["bold"]
        age = re.search(r"You +(.*?)  ○", lines[y])
        check_role(y, age.start(1), len(age[1]), "muted")
        y = next(i for i, line in enumerate(lines) if "finished pass signal" in line)
        check_role(y, lines[y].index("finished pass signal"), len("finished pass signal"), "muted")
    elif view == "decision-history":
        for label in ("History", "harbour-reviewer", "answered  Northlight"):
            y = next(i for i, line in enumerate(lines) if label in line)
            x = lines[y].index(label)
            role = "muted" if label.startswith("answered") else "text"
            check_role(y, x, len(label), role)
            if role == "text":
                assert grid[y][x][1]["bold"], lines[y]

    if view in ("timeline", "timeline-details") and width >= 110:
        assert any(line[25:26] == "▌" for line in lines), lines
    if view == "tree":
        assert any(re.search(r"Tasks   Decisions \d+   Timeline   Files", line) for line in lines), lines
    if view == "all-flows" and width >= 110:
        projects = [m.start(1) for line in lines if "since " in line
                    if (m := re.search(r"  ([A-Z]{2,}) +[◆●‖]", line))]
        assert len(projects) >= 2 and len(set(projects)) == 1, projects
    if view == "needs":
        if width == 80:
            assert lines[2].startswith(" Needs you") and lines[5][2] == "▌", lines
        assert any(re.search(r"▌[A-Z]+-Q-\d+", row) for row in lines), lines
        ids = [(y, m) for y, line in enumerate(lines)
               if (m := re.search(r"(?:^|│) +([A-Z]+-Q-\d+)  ", line))]
        assert ids, lines
        for y, match in ids:
            check_role(y, match.start(1), len(match[1]), "muted")
    elif view == "all-projects":
        y = next(i for i, line in enumerate(lines) if "With open work" in line)
        for label in ("With open work", "All registered"):
            x = lines[y].index(label)
            for _, style in grid[y][x:x + len(label)]:
                active = label == "With open work"
                assert style["bold"] == style["underline"] == active, (lines[y], style)
                if active and palette:
                    assert style["fg"] == palette["accent"], style
    elif view == "task-flow":
        badge = "● Flow running"
        y = next(i for i, line in enumerate(lines) if badge in line)
        check_role(y, lines[y].index(badge), len(badge), "success")
        y = next(i for i, line in enumerate(lines) if "█" in line)
        assert "▒" in lines[y] and "░" in lines[y]
        for x, cell in enumerate(lines[y]):
            if cell in "█▒░":
                check_role(y, x, 1, "faint" if cell == "░" else "accent")
    elif view == "task":
        assert any("Work   Decisions" in line for line in lines), lines
        assert not any("▌" in line for line in lines), lines
    elif view == "form":
        check_role(5, lines[5].index("Type"), 4, "muted")
        assert not lines[1].strip(" ─") and lines[2].startswith("  New task in "), lines
    elif view == "archive":
        assert not any("▌" in line or "‹ Completed ›" in line for line in lines), lines
    elif view == "decision-confirm":
        y = next(i for i, line in enumerate(lines) if "✓ selected" in line)
        x = lines[y].index("✓ selected")
        check_role(y, x, len("✓ selected"), "accent")
        assert all(style["bold"] for _, style in grid[y][x:x + len("✓ selected")]), lines[y]
    elif view == "actions":
        assert any("└─" in line for line in lines), lines
        y = next(i for i, line in enumerate(lines) if "Edit fields" in line)
        x = lines[y].rindex("│")
        assert lines[y][x + 1] == " ", lines
        if palette:
            assert grid[y][x+1][1]["bg"] == palette["surface"]
        assert next(i for i, line in enumerate(lines) if "Edit fields" in line) >= 5, lines
        assert "created by" in lines[4], lines
    elif view == "tree-filter":
        assert re.search(r"\d+ match, ancestors dimmed", lines[-1]), lines
    elif view == "offline" and width >= 110:
        assert "│ Ori daemon is not reachable." in lines[2], lines
        assert "│ No data loaded yet." in lines[3], lines


def check_timeline_fill(view, grid, is_fill, where):
    if view.startswith("timeline") or view == "search":
        fill_rows = [y for y, row in enumerate(grid) if any(is_fill(style) for _, style in row)]
        assert len(fill_rows) <= 1, f"{where}: selection fill on rows {fill_rows}"


def check_rgb(theme, view, size, capture, observed):
    where = f"{theme} {view} {size}"
    assert "38;2;" in capture, f"{where}: tmux did not keep RGB colours"
    for old in OLD_VALUES:
        assert old not in capture, f"{where}: old palette value {old}"
    palette = PALETTES[theme]
    for name in ("canvas", "surface"):
        assert "48;2;" + ";".join(map(str, palette[name])) in capture, (where, name)
    grid = cells(capture)
    if view == "decisions":
        check_decision_segments(grid, where, palette["accent"])
    check_timeline_fill(view, grid, lambda style: style["bg"] == palette["selection"], where)
    bars = 0
    for y, row in enumerate(grid):
        for x, (glyph, style) in enumerate(row):
            assert isinstance(style["fg"], tuple) and isinstance(style["bg"], tuple), \
                f"{where} {x},{y} {glyph!r}: cell without an RGB foreground and background {style}"
            background = role(palette, BACKGROUND_ROLES, style["bg"], f"{where} {x},{y}")
            if background == "selection":
                assert style["fg"] == palette["selection text"] and style["bold"], \
                    f"{where} {x},{y} {glyph!r}: selected cell must be selection text and bold {style}"
                if x == 0 or row[x - 1][1]["bg"] != palette["selection"]:
                    assert x > 0 and row[x - 1][0] == SELECTION_BAR, \
                        f"{where} {x},{y}: selected line must start with {SELECTION_BAR!r}, found {glyph!r} on the fill"
                    bar = row[x - 1][1]
                    assert bar["fg"] == palette["accent"] and bar["bg"] == palette["canvas"], \
                        f"{where} {x - 1},{y}: selection bar must be accent on canvas {bar}"
                    assert contrast(bar["fg"], bar["bg"]) >= MINIMUM_INDICATOR_CONTRAST, where
                    bars += 1
            if glyph == " ":
                continue
            foreground = role(palette, FOREGROUND_ROLES, style["fg"], f"{where} {x},{y} {glyph!r}")
            ratio = contrast(style["fg"], style["bg"])
            pair = (foreground, background)
            observed.setdefault(pair, ratio)
            if pair == ("faint", "canvas"):
                assert glyph in FAINT_GLYPHS, f"{where} {x},{y}: faint is for rules only, found {glyph!r}"
            else:
                assert ratio >= MINIMUM_TEXT_CONTRAST, f"{where} {x},{y} {glyph!r}: {pair} {ratio:.2f}:1"
            design = DESIGN_RATIOS[theme].get(pair)
            assert design is not None, f"{where} {x},{y} {glyph!r}: pair {pair} is not in design 2.2"
            assert abs(ratio - design) <= RATIO_TOLERANCE, f"{where}: {pair} {ratio:.3f} against design {design}"
    if view in SELECTABLE_VIEWS:
        assert bars, f"{where}: no selection bar"
    if view in ("needs", *DECISION_SELECTION_VIEWS, "decision-answered", "decision-written"):
        expected = int(view not in ("decision-answered", "decision-written"))
        assert bars == expected, (where, bars)
        focus_bars = int(view == "decision-written")
        assert sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == bars + focus_bars, where
    if view in T4_LISTS:
        assert bars == sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == 1, where
    if view == "tree-filter":
        phrase = "Release the harbour beacon"
        line = next(row for row in grid if phrase in "".join(glyph for glyph, _ in row))
        start = "".join(glyph for glyph, _ in line).index(phrase)
        assert all(style["fg"] == palette["muted"] for _, style in line[start:start + len(phrase)]), where
    if view.startswith("task"):
        assert bars <= 1, f"{where}: more than one selected row"
    if view in INPUT_VIEWS:
        assert not bars, f"{where}: focused field received the selection fill"
        assert sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == 1, where


def check_terminal(view, size, capture):
    where = f"terminal {view} {size}"
    assert "38;2" not in capture and "48;2" not in capture, f"{where}: RGB colour"
    for index in re.findall(r"[34]8;5;(\d+)", capture):
        assert int(index) < ANSI_SLOTS, f"{where}: indexed colour {index}"
    grid = cells(capture)
    if view == "decisions":
        check_decision_segments(grid, where)
    check_timeline_fill(view, grid, lambda style: style["reverse"], where)
    bars = 0
    for y, row in enumerate(grid):
        for x, (glyph, style) in enumerate(row):
            for key in ("fg", "bg"):
                assert style[key] is None or isinstance(style[key], int), (where, x, y, style)
            if style["reverse"]:
                assert style["bold"], f"{where} {x},{y}: selected cell without SGR 1"
                if x == 0 or not row[x - 1][1]["reverse"]:
                    assert x > 0 and row[x - 1][0] == SELECTION_BAR, \
                        f"{where} {x},{y}: selected line must start with {SELECTION_BAR!r}, found {glyph!r} on the fill"
                    bar = row[x - 1][1]
                    assert bar["bg"] is None and bar["fg"] is None and bar["bold"], \
                        f"{where} {x - 1},{y}: selection bar must be bold in default colours {bar}"
                    bars += 1
    if view in SELECTABLE_VIEWS:
        assert bars, f"{where}: no selection bar"
    if view in ("needs", *DECISION_SELECTION_VIEWS, "decision-answered", "decision-written"):
        expected = int(view not in ("decision-answered", "decision-written"))
        assert bars == expected, (where, bars)
        focus_bars = int(view == "decision-written")
        assert sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == bars + focus_bars, where
    if view in T4_LISTS:
        assert bars == sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == 1, where
    if view.startswith("task"):
        assert bars <= 1, f"{where}: more than one selected row"
    text = ["".join(glyph for glyph, _ in row) for row in grid]

    def styles(phrase):
        y = next((i for i, line in enumerate(text) if phrase in line), None)
        assert y is not None, f"{where}: missing {phrase!r}"
        x = text[y].index(phrase)
        return [style for _, style in grid[y][x:x + len(phrase)]]
    if view == "tree":
        assert all(s["dim"] for s in styles("next segment")), f"{where}: muted text without SGR 2"
    if view == "tree-filter":
        assert all(s["dim"] and not s["reverse"] for s in styles("Release the harbour beacon")), where
    if view in INPUT_VIEWS:
        assert not bars, f"{where}: focused field received the selection fill"
        assert sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == 1, where
    if phrase := {"form": "Colour draft", "search": "/ lantern", "register": "no-such-project"}.get(view):
        assert all(s["underline"] and not s["reverse"] for s in styles(phrase)), where
    if view == "needs":
        assert all(s["underline"] and s["bold"] for s in styles("Needs you")), where
        assert all(s["bold"] and not s["dim"] for s in styles("16")), where


def main():
    support = runpy.run_path(str(Path(__file__).with_name("check-tui.py")))
    binary = str(Path(sys.argv[1]).resolve(strict=True))
    for theme in support["THEMES"]:
        observed = {}
        for width, height in SIZES:
            with tempfile.TemporaryDirectory(prefix="ot-color-") as tmp, ExitStack() as stack:
                directory = Path(tmp).resolve()
                cli, admin, fixture = support["seed"](binary, directory, stack)
                support["ready_search"](admin, fixture)
                empty_cli = support["start_daemon"](stack, binary, directory / "empty-registry", os.environ)
                disconnected = stack.enter_context(socket.socket())
                disconnected.bind(("127.0.0.1", 0))
                disconnected_port = disconnected.getsockname()[1]
                terminal = support["Terminal"](stack, directory, binary, cli[2])
                empty = Path(fixture["projects"]["HRB"])
                renamed = empty.with_suffix(".moved")
                terminal.resize(width, height)
                size = f"{width}x{height}"

                def check(view, heading, hint="", *, technical=False):
                    if view == "tree":
                        capture = terminal.project_ready()
                    elif view == "projects":
                        capture = terminal.ready(heading, loaded=support["project_picker"])
                    elif view == "decisions":
                        capture = terminal.decisions_ready()
                    else:
                        capture = terminal.ready(heading, hint)
                    screen = support["plain_capture"](capture)
                    check_layout(view, cells(capture), width, theme)
                    support["check_capture"](screen, fixture, width, technical=technical)
                    if theme == "terminal":
                        check_terminal(view, size, capture)
                    else:
                        check_rgb(theme, view, size, capture, observed)
                    return screen

                terminal.launch(theme=theme, port=empty_cli[2])
                terminal.wait("R register this directory")
                check("empty", "No projects yet")
                terminal.launch(theme=theme, port=disconnected_port)
                check("offline", "Ori daemon is not reachable.")
                terminal.launch(theme=theme)
                check("needs", "Which lamp supplier")
                ids = fixture["ids"]["BCN"]
                terminal.keys("2")
                check("decisions", "oldest first")
                terminal.click(ids["many_options"])
                check("decision", "Options  25")
                terminal.keys("Enter")
                check("decision-confirm", f"Record “Berth 1” for {ids['many_options']}?", "enter record answer")
                terminal.keys("Escape")
                terminal.wait("option 1 of 25")
                terminal.keys("w")
                check("decision-written", "Written answer", "ctrl-s record answer")
                terminal.keys("Escape")
                terminal.wait("option 1 of 25")
                terminal.keys("Escape")
                terminal.decisions_ready()
                terminal.keys("Tab")
                terminal.ready("newest answer first", loaded=lambda s: "▌" in s)
                terminal.click(ids["answered"])
                check("decision-answered", "Steel survives the salt spray.")
                terminal.launch(theme=theme)
                terminal.wait_row("▌", "Which lamp supplier")
                terminal.keys("p")
                check("projects", "All projects")
                terminal.keys("Escape")
                terminal.wait_row("▌", "Which lamp supplier")
                terminal.keys("?")
                check("keys", "Keys", "esc close")
                terminal.launch(project=fixture["projects"]["BCN"], theme=theme)
                terminal.project_ready()
                support["open_lantern_search"](terminal, fixture)
                check("search", "/ lantern▏", "enter open")
                terminal.keys("Escape")
                terminal.project_ready()
                terminal.keys("3")
                terminal.wait(support["TIMELINE_FILTER"])
                check("timeline", "Today")
                terminal.keys("i")
                check("timeline-details", "Recorded ", technical=True)
                terminal.keys("f")
                check("timeline-filter", "Filter events", support["TIMELINE_FILTER_HINT"])
                terminal.launch(project=fixture["projects"]["BCN"], theme=theme)
                check("tree", "Release the harbour beacon")
                terminal.keys("f")
                terminal.wait("Filter ▏")
                terminal.type("lantern")
                terminal.keys("Enter")
                check("tree-filter", "ancestors dimmed")
                terminal.keys("x")
                terminal.ready("Open", loaded=support["loaded_project"])
                terminal.keys("BTab")
                name = "Light characteristic chart"
                screen = check("project-files", name)
                link = next(line for line in screen.splitlines() if name in line)
                owner = fixture["ids"]["BCN"]["root"]
                assert (owner in link) == (width >= 100), link
                assert "You · " in link and "https://" in link and "link" in link, link
                terminal.keys("Home", "Down")
                terminal.wait_row("▌", name)
                terminal.wait("https://example.test/charts/beacon")
                terminal.wait_row("beacon-report.txt", owner if width >= 100 else "stored", "stored", "25 B")
                terminal.keys("4")
                check("all-tasks", "All tasks  Open", " shown")
                terminal.keys("5")
                check("all-flows", "All flows  Active")
                terminal.keys("6")
                check("all-projects", "With open work")
                terminal.launch(project=fixture["projects"]["BCN"], theme=theme)
                terminal.project_ready()
                terminal.click("Release the harbour beacon")
                check("task", "Next step")
                terminal.click("Files")
                check("task-files", "Read-only here. Agents store and link files over MCP or the CLI.")
                terminal.click("Flow")
                check("task-flow", "3 of 8 rounds used, 1 in progress")
                terminal.click("Work")
                terminal.wait("Next step")
                terminal.keys("a")
                check("actions", "Archive branch")
                terminal.keys("x")
                check("archive", "Archive is not available yet:", "esc cancel")
                terminal.keys("Escape")
                terminal.gone("Archive is not available yet:")
                terminal.keys("s")
                check("status", "was ◐ In progress")
                terminal.keys("Right", "Right", "Right")
                terminal.wait("Closed as")
                terminal.keys("Enter")
                root = fixture["ids"]["BCN"]["root"]
                terminal.wait("open decision")
                check("status-refused", f"Ori did not close {root}.", "enter retry")
                terminal.keys("Escape")
                terminal.wait("Discard changes?")
                terminal.keys("Enter")
                terminal.gone("Discard changes?")
                terminal.keys("e")
                check("edit", "set when the task was created", "ctrl-s save")
                terminal.keys("Escape")
                terminal.gone("set when the task was created")
                terminal.keys("k")
                check("link", "to another task", "ctrl-s link")
                terminal.keys("Escape")
                terminal.gone("to another task")
                terminal.keys("Escape")
                terminal.wait_row("Open", "All", "Archived")
                terminal.project_ready()
                terminal.keys("N")
                terminal.wait("New task in")
                terminal.wait("‹ Task ›")
                terminal.keys("Tab")
                terminal.type("Colour draft")
                check("form", "Colour draft", "ctrl-s create")
                terminal.keys("Escape")
                check("discard", "Discard changes?", "enter discard")
                terminal.keys("Enter")
                terminal.project_ready()
                terminal.keys("R")
                terminal.wait("Register a project")
                terminal.keys("C-u")
                terminal.type("no-such-project")
                terminal.keys("C-s")
                check("register", "Give the absolute path of an existing directory.", "ctrl-s register")
                terminal.launch(theme=theme)
                terminal.wait("Which lamp supplier")
                renamed_before = False
                try:
                    empty.rename(renamed)
                    renamed_before = True
                    terminal.keys("r")
                    check("read-error", "Cannot read the project folder")
                finally:
                    if renamed_before:
                        renamed.rename(empty)
                terminal.keys("r")
                check("toast", "HRB is readable again.", "✓")
                terminal.finish()
                assert terminal.tm("display-message", "-p", "#{alternate_on} #{mouse_sgr_flag}").strip() == "0 0"
        if theme != "terminal":
            missing = [pair for pair in REQUIRED_PAIRS if pair not in observed]
            assert not missing, f"{theme}: pairs not emitted {missing}"
            for (fg, bg), ratio in sorted(observed.items()):
                print(f"{theme} {fg} on {bg} {ratio:.2f}:1", flush=True)
        print(f"{theme} palette, contrast and terminal restoration passed", flush=True)
    invalid = subprocess.run([binary, "tui", "--theme", "unknown"], capture_output=True, text=True)
    assert invalid.returncode and "invalid value" in invalid.stderr and "light" in invalid.stderr, invalid.stderr


if __name__ == "__main__":
    main()
