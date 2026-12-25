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

SIZES = ((80, 24), (120, 36), (160, 48))
MINIMUM_TEXT_CONTRAST = 4.5
MINIMUM_INDICATOR_CONTRAST = 3.0
RATIO_TOLERANCE = 0.005
ANSI_SLOTS = 16
FAINT_GLYPHS = frozenset("─│└┌┐┘")
GUIDE_GLYPHS = frozenset("│├└░")
SELECTION_BAR = "▌"
DECISION_SELECTION_VIEWS = ("decisions", "decision")
T4_LISTS = {"tree", "all-tasks", "all-flows", "all-projects", "project-files", "tree-filter"}
SELECTABLE_VIEWS = T4_LISTS | {"needs", "actions", "projects", "timeline", "timeline-details", "task-files", "search", *DECISION_SELECTION_VIEWS}
INPUT_VIEWS = {"form", "register", "status", "status-refused", "edit", "link", "decision-confirm", "timeline-filter", "decision-written"}
MODAL_VIEWS = INPUT_VIEWS - {"decision-confirm"} | {"actions", "archive", "discard", "search", "keys", "projects"}
TOP_ROWS = 2
OLD_VALUES = ("220;233;250", "34;64;106", "48;5;25", "10;14;20", "14;20;28", "19;27;38", "121;137;159", "250;251;252", "0;119;124", "168;100;0", "101;113;130", "97;108;125")

FOREGROUND_ROLES = ("text", "ident", "muted", "faint", "guide", "accent", "progress", "selection text", "success", "failure", "attention", "needs", "cursor edge")
BACKGROUND_ROLES = ("canvas", "surface", "bar", "selection")
SCRIMS = {'light': ((11, 18, 46), 45), 'dark': ((7, 11, 28), 56)}
PALETTES = {
    'light': {
        'canvas': (237, 240, 250),
        'surface': (250, 252, 255),
        'bar': (224, 230, 244),
        'cursor edge': (181, 18, 120),
        'text': (15, 24, 59),
        'ident': (53, 69, 122),
        'muted': (74, 90, 143),
        'faint': (184, 196, 227),
        'guide': (104, 120, 172),
        'accent': (168, 20, 120),
        'progress': (0, 85, 196),
        'selection': (20, 39, 107),
        'selection text': (250, 252, 255),
        'success': (11, 110, 46),
        'failure': (189, 26, 26),
        'attention': (133, 76, 0),
        'needs': (100, 30, 196),
    },
    'dark': {
        'canvas': (10, 15, 36),
        'surface': (18, 28, 61),
        'bar': (29, 43, 89),
        'cursor edge': (255, 210, 46),
        'text': (238, 243, 255),
        'ident': (184, 202, 242),
        'muted': (149, 171, 222),
        'faint': (50, 70, 133),
        'guide': (101, 126, 189),
        'accent': (255, 122, 208),
        'progress': (82, 191, 255),
        'selection': (56, 228, 255),
        'selection text': (6, 19, 36),
        'success': (76, 227, 150),
        'failure': (255, 118, 110),
        'attention': (255, 210, 46),
        'needs': (196, 148, 255),
    },
}
REQUIRED_PAIRS = (
    ("text", "canvas"), ("accent", "canvas"), ("muted", "canvas"),
    ("ident", "surface"), ("progress", "surface"), ("needs", "surface"), ("failure", "surface"),
    ("success", "surface"), ("attention", "surface"), ("guide", "surface"),
    ("muted", "bar"), ("accent", "bar"), ("needs", "bar"), ("success", "bar"),
    ("selection text", "selection"), ("faint", "canvas"),
)
SURFACE_ROLES = ("canvas", "surface", "bar")
S1_RATIOS = {
    'light': {
        'text': (15.19, 16.83, 13.83),
        'ident': (8.08, 8.95, 7.35),
        'muted': (5.86, 6.49, 5.33),
        'accent': (6.08, 6.73, 5.53),
        'progress': (5.96, 6.60, 5.42),
        'needs': (7.31, 8.09, 6.65),
        'failure': (5.55, 6.14, 5.05),
        'attention': (6.09, 6.74, 5.54),
        'success': (5.62, 6.22, 5.11),
    },
    'dark': {
        'text': (17.08, 15.01, 12.26),
        'ident': (11.54, 10.14, 8.28),
        'muted': (8.27, 7.27, 5.94),
        'accent': (8.08, 7.10, 5.80),
        'progress': (9.27, 8.14, 6.65),
        'needs': (8.16, 7.17, 5.85),
        'failure': (7.29, 6.41, 5.23),
        'attention': (13.11, 11.52, 9.41),
        'success': (11.51, 10.11, 8.26),
    },
}
S1_SINGLE_RATIOS = {
    'light': {
        ('selection text', 'selection'): 13.34,
        ('guide', 'canvas'): 3.79,
        ('guide', 'surface'): 4.19,
        ('cursor edge', 'canvas'): 5.55,
    },
    'dark': {
        ('selection text', 'selection'): 12.17,
        ('guide', 'canvas'): 4.76,
        ('guide', 'surface'): 4.19,
        ('cursor edge', 'canvas'): 13.11,
    },
}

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
        if "Open  Answered  All" in text:
            for label in ("Open", "Answered", "All"):
                column = text.index(label, text.index("Open  Answered  All"))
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


ID_ROLES = {"T": "ident", "S": "ident", "M": "ident", "D": "failure", "Q": "needs", "B": "muted"}
STATUS_ROLES = {"In progress": "progress", "■ Blocked": "failure", "◇ Paused": "attention", "Blocked": "failure", "Open": "needs", "Paused": "attention", "Closed": "success", "Answered": "success", "Planned": "muted", "Rejected": "muted"}
FLOW_MARK_ROLES = {"◌": "muted", "●": "success", "◐": "needs", "◇": "attention", "✓": "progress"}
SEVERITIES = ("Low", "Medium", "High", "Critical")
TREE_ID = re.compile(r"BCN-([A-Z])-\d+")
PROGRESS = re.compile(r"\[(\d+)/(\d+)\]")


def check_tree_roles(view, grid, palette):
    """Every unselected tree row paints each fact in its role (S3)."""
    lines = ["".join(ch for ch, _ in row) for row in grid]
    divider = next((line.index("│") for line in lines[TOP_ROWS:TOP_ROWS + 1] if "│" in line), None)
    rows = 0
    for y, line in enumerate(lines):
        match = TREE_ID.search(line)
        if not match or y < TOP_ROWS or (divider is not None and match.start() > divider):
            continue
        end = divider if divider is not None else len(line)
        if not any(line[:end].rstrip().endswith(f" {label}") for label in STATUS_ROLES):
            continue
        cells_ = grid[y][:end]
        if any(style["bg"] == palette["selection"] for _, style in cells_):
            continue
        if all(style["fg"] == palette["muted"] for glyph, style in cells_ if glyph != " "):
            continue
        text = line[:end].rstrip()

        def check(x, length, role, bold=None):
            for _, style in cells_[x:x + length]:
                assert style["fg"] == palette[role], (view, text, line[x:x + length], role, style)
                if bold is not None:
                    assert style["bold"] == bold, (view, text, line[x:x + length], bold)

        rows += 1
        id_x = match.start()
        kind = match[1]
        check(id_x, len(match[0]), ID_ROLES[kind], True if kind == "M" else None)
        mark_x = id_x + len(match[0]) + 1
        assert text[mark_x] in FLOW_MARK_ROLES and text[mark_x + 1] == " ", (view, text)
        check(mark_x, 1, FLOW_MARK_ROLES[text[mark_x]])
        for x, ch in enumerate(text[:id_x]):
            if ch in "│├└":
                check(x, 1, "guide")
            elif ch in "▾▸·":
                check(x, 1, "muted")
        for label, role in STATUS_ROLES.items():
            if text.endswith(label):
                check(len(text) - len(label), len(label), role)
                text_before = text[:len(text) - len(label)].rstrip()
                break
        else:
            raise AssertionError(f"{view}: row without a status chip: {text}")
        for severity in SEVERITIES:
            if text_before.endswith(severity):
                check(len(text_before) - len(severity), len(severity), "failure" if severity in ("High", "Critical") else "attention" if severity == "Medium" else "muted", severity in ("High", "Critical"))
        if progress := PROGRESS.search(text):
            done, total = int(progress[1]), int(progress[2])
            if done == 0:
                check(progress.start(), len(progress[0]), "muted")
            elif done == total:
                check(progress.start(), len(progress[0]), "success")
            else:
                check(progress.start(), 1, "muted")
                check(progress.start(1), len(progress[1]), "success", True)
                check(progress.end(1), len(progress[0]) - progress.end(1) + progress.start(), "muted")
        title_x = id_x + len(match[0]) + 3
        if view == "tree":
            check(title_x, 1, "text")
    assert rows >= (5 if view == "tree" else 1), (view, rows)


RAIL_STATUS_ROLES = {"◐ Flows waiting": "needs", "● Active flows": "progress", "? Open decisions": "needs", "■ Blocked tasks": "failure"}


def check_needs_roles(view, grid, palette):
    """Queue rows keep the group colour; the project key is Ident; the rail status lines use the state roles (S4)."""
    lines = ["".join(ch for ch, _ in row) for row in grid]
    divider = next((line.index("│") for line in lines[TOP_ROWS + 1:TOP_ROWS + 2] if "│" in line), None)
    rows = 0
    group = None
    columns = set()
    for y, line in enumerate(lines):
        if y < TOP_ROWS:
            continue
        end = divider if divider is not None else len(line)
        text = line[:end].rstrip()
        stripped = text.lstrip(" ▌")
        heading = re.match(r"── (DECISIONS|BLOCKED|WAITING|IN PROGRESS)", stripped)
        if heading:
            group = heading[1]
            continue
        if group is None or any(style["bg"] == palette["selection"] for _, style in grid[y][:end]):
            continue
        match = re.match(r"(?:(?P<queue>[?◐]) )?(?P<id>[A-Z]+-[A-Z]+-\d+) +(?:(?P<mark>[◌●◐◇✓]) +)?(?P<title>\S.*)", stripped)
        if not match:
            continue
        glyph_x = len(text) - len(stripped)
        queue = match["queue"]
        assert (queue is None) == (group in ("BLOCKED", "IN PROGRESS")), (view, group, text)
        assert group in ("BLOCKED", "IN PROGRESS") or queue == ("?" if group == "DECISIONS" else "◐"), (view, group, text)
        role = {"DECISIONS": "needs", "BLOCKED": "failure", "WAITING": "needs", "IN PROGRESS": "progress"}[group]
        if queue:
            assert grid[y][glyph_x][1]["fg"] == palette[role], (view, text, grid[y][glyph_x][1])
        id_x = text.index(match["id"], glyph_x)
        for x in range(id_x, id_x + len(match["id"])):
            assert grid[y][x][1]["fg"] == palette[role], (view, text, x, role, grid[y][x][1])
        if match["mark"]:
            mark_x = glyph_x + match.start("mark")
            assert grid[y][mark_x][1]["fg"] == palette[FLOW_MARK_ROLES[match["mark"]]], (view, text, mark_x, grid[y][mark_x][1])
        columns.add(text.index(match["title"], id_x + len(match["id"])))
        rows += 1
    assert len(columns) == 1, (view, columns, group, lines[:14])
    assert rows >= 4, (view, rows)
    if divider is not None:
        for y, line in enumerate(lines):
            for label, role in RAIL_STATUS_ROLES.items():
                if (x := line.find(label, divider)) >= 0:
                    for cx in range(x, x + len(label)):
                        assert grid[y][cx][1]["fg"] == palette[role], (view, line, label, role)


FLOW_GLYPH_ROLES = {"●": "success", "◐": "needs", "◇": "attention", "✓": "progress"}
FLOW_ROW = re.compile(r"^(?P<glyph>[◐●◇✓]) (?P<id>[A-Z]+-[A-Z]+-\d+) +(?P<title>.*?) +(?P<project>[A-Z0-9]+) (?P<state>[◐●◇✓] (?:Running|Waiting|Paused|Closed)) +(?P<budget>→\S+|\d+/\S+|—)$")
PROJECT_ROW = re.compile(r"^(?P<key>\[[A-Z0-9]+\]) (?P<name>\S+) +(?P<path>\S+) +(?P<counts>\d+ open · +\d+ dec · +\d+ flows?)$")


def check_flow_roles(view, grid, palette):
    """Flow rows paint glyph and state in the flow role, IDs and project keys as Ident, budget as Text and Muted (S5)."""
    lines = ["".join(ch for ch, _ in row) for row in grid]
    rows = 0
    for y, line in enumerate(lines):
        divider = line.find("│")
        text = (line[:divider] if divider >= 0 else line).rstrip()
        stripped = text.lstrip("▌ ")
        match = FLOW_ROW.match(stripped)
        if not match or any(style["bg"] == palette["selection"] for _, style in grid[y][:len(text)]):
            continue
        offset = len(text) - len(stripped)

        def check(label, start, role, bold=None):
            for _, style in grid[y][start:start + len(label)]:
                assert style["fg"] == palette[role], (view, text, label, role, style)
                if bold is not None:
                    assert style["bold"] == bold, (view, text, label, bold)

        check(match["glyph"], offset, FLOW_GLYPH_ROLES[match["glyph"]])
        check(match["id"], text.index(match["id"], offset), "ident")
        project_x = text.rindex(match["project"] + " " + match["state"])
        check(match["project"], project_x, "ident")
        state_x = project_x + len(match["project"]) + 1
        check(match["state"], state_x, FLOW_GLYPH_ROLES[match["state"][0]])
        budget_x = text.rindex(match["budget"])
        if "/" in match["budget"]:
            used, cap = match["budget"].split("/", 1)
            check(used, budget_x, "text", True)
            check("/" + cap, budget_x + len(used), "muted")
        else:
            check(match["budget"], budget_x, "muted")
        rows += 1
    assert rows >= 3, (view, rows)


def check_project_roles(view, grid, palette):
    """Project rows paint the key as Ident and the name as Text (S5)."""
    lines = ["".join(ch for ch, _ in row) for row in grid]
    rows = 0
    for y, line in enumerate(lines):
        divider = line.find("│")
        text = (line[:divider] if divider >= 0 else line).strip("▌ ").rstrip()
        match = PROJECT_ROW.match(text)
        if not match or any(style["bg"] == palette["selection"] for _, style in grid[y]):
            continue
        key_x = line.index(match["key"])
        for _, style in grid[y][key_x:key_x + len(match["key"])]:
            assert style["fg"] == palette["ident"], (view, line, style)
        name_x = key_x + len(match["key"]) + 1
        for _, style in grid[y][name_x:name_x + len(match["name"])]:
            assert style["fg"] == palette["text"], (view, line, style)
        rows += 1
    assert rows >= 2, (view, rows)


def check_layout(view, grid, width, theme):
    lines = ["".join(ch for ch, _ in row) for row in grid]
    palette = PALETTES.get(theme)

    def check_role(y, x, length, role):
        styles = [style for _, style in grid[y][x:x + length]]
        assert len(styles) == length
        for style in styles:
            if palette:
                assert style["fg"] == palette[role], (view, lines[y], x, role, style)
            elif role in ("muted", "faint", "guide"):
                assert style["dim"], (view, lines[y], role, style)
            elif role == "success":
                assert style["fg"] == 2, (view, lines[y], style)
            elif role == "progress":
                assert style["fg"] == 6, (view, lines[y], style)
            else:
                assert style["bold"], (view, lines[y], style)

    if view == "task-history-status":
        y = next(i for i, line in enumerate(lines) if "○ Planned → ◐ In progress" in line)
        for label, role in (("You", "needs"), ("○ Planned →", "muted"), ("◐ In progress", "progress")):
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
            role = "muted" if label.startswith("answered") else "text" if label == "History" else "accent"
            check_role(y, x, len(label), role)
            if role != "muted":
                assert grid[y][x][1]["bold"], lines[y]

    if view in ("timeline", "timeline-details") and width >= 110:
        assert any(line[:1] == "▌" for line in lines), lines
    if view == "tree":
        assert ("4 Tasks" if width == 80 else "4 Tasks  5 Flows  6 Files") in lines[1], lines
        assert "Open  All  Archived" in lines[1] and "f filter" not in lines[1], lines
    if view in ("tree", "tree-filter") and palette:
        check_tree_roles(view, grid, palette)
    if view == "all-flows" and palette and width >= 110:
        check_flow_roles(view, grid, palette)
    if view == "all-projects" and palette and width >= 110:
        check_project_roles(view, grid, palette)
    if view=="all-flows":
        rows = [line.split("│")[0] for line in lines if re.search(r"[◐●◇✓] [A-Z]+-[A-Z]+-\d+",line.split("│")[0])]
        assert rows and all(len(row.rstrip())<=width for row in rows),lines
    if view=="needs":
        assert "── DECISIONS ──" in "\n".join(lines),lines
        if palette and width >= 110:
            check_needs_roles(view, grid, palette)
        assert any(re.search(r"▌\? [A-Z]+-Q-\d+",row) for row in lines),lines
    elif view == "all-projects":
        y = 1
        assert "With open work  All registered" in lines[y], lines
        for label in ("With open work", "All registered"):
            x = lines[y].index(label)
            for _, style in grid[y][x:x + len(label)]:
                active = label == "All registered"
                assert style["bold"] == style["underline"] == active, (lines[y], style)
                if active and palette:
                    assert style["fg"] == palette["accent"], style
    elif view == "task-flow":
        badge = "● Running"
        y = next(i for i, line in enumerate(lines) if badge in line)
        check_role(y, lines[y].index(badge), len(badge), "success")
        y = next(i for i, line in enumerate(lines) if "█" in line)
        assert "▒" in lines[y] and "░" in lines[y]
        for x, cell in enumerate(lines[y]):
            if cell in "█▒░":
                check_role(y, x, 1, {"█": "success", "▒": "progress", "░": "guide"}[cell])
    elif view == "task":
        assert any("Work  Decisions" in line for line in lines), lines
        assert any("▌" in line for line in lines), lines
    elif view=="form":
        y=next(i for i,line in enumerate(lines) if " Type" in line)
        check_role(y,lines[y].index("Type"),4,"muted")
        assert any("┌" in line for line in lines) and "New task in" in "\n".join(lines)
    elif view == "archive":
        assert not any("▌" in line or "‹ Completed ›" in line for line in lines), lines
    elif view == "decision-confirm":
        y = next(i for i, line in enumerate(lines) if "✓ selected" in line)
        x = lines[y].index("✓ selected")
        check_role(y, x, len("✓ selected"), "accent")
        assert all(style["bold"] for _, style in grid[y][x:x + len("✓ selected")]), lines[y]
    elif view=="actions":
        top=next(i for i,line in enumerate(lines) if "┌ Actions" in line)
        x=lines[top].index("┌ Actions")
        bottom=next(i for i in range(top+1,len(lines)) if lines[i][x]=="└")
        assert any("Edit fields" in line for line in lines[top:bottom]),lines
    elif view == "tree-filter":
        assert re.search(r"\d+ match, ancestors dimmed", lines[-1]), lines
    elif view == "offline" and width >= 110:
        assert any("Ori daemon is not reachable." in line for line in lines),lines
        assert any("No data loaded yet." in line for line in lines),lines


def check_timeline_fill(view, grid, is_fill, where):
    if view.startswith("timeline") or view == "search":
        fill_rows = [y for y, row in enumerate(grid) if y >= TOP_ROWS and any(is_fill(style) for _, style in row)]
        assert len(fill_rows) <= 1, f"{where}: selection fill on rows {fill_rows}"


def scrimmed(theme):
    """The colour a modal scrim turns an RGB value into under the theme."""
    overlay, percent = SCRIMS[theme]
    return lambda rgb: tuple((v * (100 - percent) + over * percent + 50) // 100 for v, over in zip(rgb, overlay))


def check_contrast(theme, view, grid, where, observed):
    """Every cell of an RGB capture maps to a palette role, meets its ratio, and the scrimmed backdrop carries scrimmed colours; returns the selection bars."""
    palette = PALETTES[theme]
    dimmed = scrimmed(theme)
    scrim_fgs = {dimmed(palette[name]) for name in FOREGROUND_ROLES}
    scrim_bgs = {dimmed(palette[name]) for name in BACKGROUND_ROLES}
    bars = 0
    for y, row in enumerate(grid):
        for x, (glyph, style) in enumerate(row):
            assert isinstance(style["fg"], tuple) and isinstance(style["bg"], tuple), \
                f"{where} {x},{y} {glyph!r}: cell without an RGB foreground and background {style}"
            if style["bg"] in scrim_bgs:
                assert style["fg"] in scrim_fgs, (where, x, y, style)
                continue
            background = role(palette, BACKGROUND_ROLES, style["bg"], f"{where} {x},{y}")
            if background == "selection":
                assert style["fg"] == palette["selection text"] and style["bold"], \
                    f"{where} {x},{y} {glyph!r}: selected cell must be selection text and bold {style}"
                if y >= TOP_ROWS and (x == 0 or row[x-1][1]["bg"] != palette["selection"]):
                    assert x > 0 and row[x - 1][0] == SELECTION_BAR, \
                        f"{where} {x},{y}: selected line must start with {SELECTION_BAR!r}, found {glyph!r} on the fill"
                    bar = row[x - 1][1]
                    assert bar["fg"] == palette["cursor edge"] and bar["bg"] == palette["canvas"], \
                        f"{where} {x - 1},{y}: selection bar must be accent on canvas {bar}"
                    assert contrast(bar["fg"], bar["bg"]) >= MINIMUM_INDICATOR_CONTRAST, where
                    bars += 1
            if glyph == " ":
                continue
            foreground = role(palette, FOREGROUND_ROLES, style["fg"], f"{where} {x},{y} {glyph!r}")
            ratio = contrast(style["fg"], style["bg"])
            pair = (foreground, background)
            observed.setdefault(pair, ratio)
            if foreground == "faint":
                assert glyph in FAINT_GLYPHS, f"{where} {x},{y}: faint is for rules only, found {glyph!r}"
            elif foreground == "guide":
                assert glyph in GUIDE_GLYPHS, f"{where} {x},{y}: guide is for tree guides and meter tracks, found {glyph!r}"
                assert ratio >= MINIMUM_INDICATOR_CONTRAST, f"{where} {x},{y}: guide {ratio:.2f}:1"
            elif glyph == SELECTION_BAR and style["fg"] == palette["cursor edge"]:
                assert ratio >= MINIMUM_INDICATOR_CONTRAST, where
            else:
                assert ratio >= MINIMUM_TEXT_CONTRAST, f"{where} {x},{y} {glyph!r}: {pair} {ratio:.2f}:1"
    return bars


def check_observed_pairs(theme, observed):
    """Every required pair appears in the captures and every observed ratio equals the S1 table."""
    missing = [pair for pair in REQUIRED_PAIRS if pair not in observed]
    assert not missing, f"{theme}: pairs not emitted {missing}"
    expected = {(name, surface): ratio for name, ratios in S1_RATIOS[theme].items() for surface, ratio in zip(SURFACE_ROLES, ratios)}
    expected.update(S1_SINGLE_RATIOS[theme])
    for pair, ratio in sorted(observed.items()):
        if pair in expected:
            assert abs(ratio - expected[pair]) <= RATIO_TOLERANCE + 1e-9, f"{theme} {pair}: observed {ratio:.3f}:1, S1 table {expected[pair]:.2f}:1"


def check_rgb(theme, view, size, capture, observed):
    where = f"{theme} {view} {size}"
    assert "38;2;" in capture, f"{where}: tmux did not keep RGB colours"
    for old in OLD_VALUES:
        assert old not in capture, f"{where}: old palette value {old}"
    palette = PALETTES[theme]
    modal = view in MODAL_VIEWS
    grid = cells(capture)
    dimmed = scrimmed(theme)
    required = [palette["bar"], dimmed(palette["canvas"]) if modal else palette["canvas"]]
    if modal:
        required.append(palette["surface"])
    emitted = {"48;2;" + ";".join(map(str, rgb)) for rgb in required}
    for code in emitted:
        assert code in capture, (where, code)
    if view == "decisions":
        check_decision_segments(grid, where, palette["accent"])
    check_timeline_fill(view, grid, lambda style: style["bg"] == palette["selection"], where)
    bars = check_contrast(theme, view, grid, where, observed)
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
        phrase = "Release the harbour"
        line = next(row for row in grid if phrase in "".join(glyph for glyph, _ in row))
        start = "".join(glyph for glyph, _ in line).index(phrase)
        assert all(style["fg"] == palette["muted"] for _, style in line[start:start + len(phrase)]), where
    if view.startswith("task"):
        assert bars <= 1, f"{where}: more than one selected row"
    if view in INPUT_VIEWS:
        assert not bars, f"{where}: focused field received the selection fill"
        assert sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == 1, where


def check_terminal(view, size, capture, exact):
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
                if y >= TOP_ROWS and (x == 0 or not row[x-1][1]["reverse"]):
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

    def styles_at(y, phrase):
        x = text[y].index(phrase)
        return [style for _, style in grid[y][x:x + len(phrase)]]

    def styles(phrase):
        y = next((i for i, line in enumerate(text) if phrase in line), None)
        assert y is not None, f"{where}: missing {phrase!r}"
        x = text[y].index(phrase)
        return [style for _, style in grid[y][x:x + len(phrase)]]
    if view == "tree":
        assert all(s["dim"] for s in styles("keys")), f"{where}: muted text without SGR 2"
        row = next(i for i, line in enumerate(text) if "BCN-M-4" in line)
        assert all(s["fg"] == 6 for s in styles_at(row, "In progress")), f"{where}: In progress is not SGR 36"
        row = next(i for i, line in enumerate(text) if "BCN-S-6" in line)
        assert all(s["fg"] == 5 for s in styles_at(row, "◐")), f"{where}: waiting flow mark is not SGR 35"
        assert "Waiting" not in text[row], f"{where}: task row writes the flow word"
    if view in ("task", "task-work"):
        assert not any(s["underline"] for s in styles("Next step")), f"{where}: box cell carries SGR 4"
    if view == "tree-filter":
        assert all(s["dim"] and not s["reverse"] for s in styles("Release the harbour")), where
    if view in INPUT_VIEWS:
        assert not bars, f"{where}: focused field received the selection fill"
        assert sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == 1, where
    phrase = {"form": "Colour draft", "search": "/ lantern", "register": "no-such-project"}.get(view)
    if phrase and (exact or any(phrase in line for line in text)):
        assert all(s["underline"] and not s["reverse"] for s in styles(phrase)), where
    if view == "needs":
        assert all(s["reverse"] and s["bold"] for s in styles("Needs you")), where
        assert all(s["bold"] and not s["dim"] for s in styles("19")), where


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
                        check_terminal(view, size, capture, True)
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
                terminal.open_row(ids["many_options"])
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
                terminal.keys("v")
                terminal.ready("newest answer first", loaded=lambda s: "▌" in s)
                terminal.open_row(ids["answered"])
                check("decision-answered", "Steel survives the salt spray.")
                terminal.launch(theme=theme)
                terminal.wait_row("▌", "Which lamp supplier")
                terminal.keys("P")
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
                terminal.wait(support["TIMELINE_ZONE"])
                check("timeline", support["newest_day_heading"](admin, project=fixture["projects"]["BCN"]))
                terminal.keys("i")
                check("timeline-details", "Recorded ", technical=True)
                terminal.keys("F")
                check("timeline-filter", "Filters", support["TIMELINE_FILTER_HINT"])
                terminal.launch(project=fixture["projects"]["BCN"], theme=theme)
                check("tree", "Release the harbour beacon")
                terminal.filter_tasks("lantern")
                check("tree-filter", "ancestors dimmed")
                terminal.keys("x")
                terminal.ready("Open", loaded=support["loaded_project"])
                terminal.keys("6")
                name = "Light characteristic chart"
                screen = check("project-files", name)
                link = next(line for line in screen.splitlines() if name in line)
                assert "link" in link,link
                terminal.keys("Home","Down")
                terminal.wait_row("▌",name)
                terminal.keys("Enter")
                terminal.wait("https://example.test/charts/beacon")
                terminal.keys("Escape")
                terminal.wait_row("beacon-report.txt","stored","25 B")
                terminal.keys("p","4")
                check("all-tasks", "Open  All  Archived", " shown")
                terminal.keys("5")
                check("all-flows", "4/8r")
                terminal.keys("6")
                check("all-projects", "With open work")
                terminal.launch(project=fixture["projects"]["BCN"], theme=theme)
                terminal.project_ready()
                terminal.open_row("Release the harbour beacon")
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
                terminal.keys("a","l")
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
                terminal.wait("Register project")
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
                    check("read-error", "could not be read:")
                finally:
                    if renamed_before:
                        renamed.rename(empty)
                terminal.keys("r")
                check("toast", "HRB is readable again.", "✓")
                terminal.finish()
                assert terminal.tm("display-message", "-p", "#{alternate_on} #{mouse_sgr_flag}").strip() == "0 0"
        if theme != "terminal":
            check_observed_pairs(theme, observed)
            for (fg, bg), ratio in sorted(observed.items()):
                print(f"{theme} {fg} on {bg} {ratio:.2f}:1", flush=True)
        print(f"{theme} palette, contrast and terminal restoration passed", flush=True)
    invalid = subprocess.run([binary, "tui", "--theme", "unknown"], capture_output=True, text=True)
    assert invalid.returncode and "invalid value" in invalid.stderr and "light" in invalid.stderr, invalid.stderr


if __name__ == "__main__":
    main()
