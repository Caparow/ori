"""Verify the styles and roles of captured terminal cells."""
import re

MINIMUM_TEXT_CONTRAST = 4.5
MINIMUM_INDICATOR_CONTRAST = 3.0
RATIO_TOLERANCE = 0.005
ANSI_SLOTS = 16
FAINT_GLYPHS = frozenset("─│└┌┐┘")
HINT_SEPARATOR = "·"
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
        if not re.fullmatch(r"[ ▌└├│░·▸▾0-9]*", line[:match.start()]):
            continue
        assert any(line[:end].rstrip().endswith(f" {label}") for label in STATUS_ROLES), (view, line)
        cells_ = grid[y][:end]
        if any(style["bg"] == palette["selection"] for _, style in cells_):
            continue
        context = view == "tree-filter" and match[0] == "BCN-T-3"
        muted = all(style["fg"] == palette["muted"] for glyph, style in cells_ if glyph != " ")
        assert muted == context, (view, line)
        if context:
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
        title = re.split(r"  |(?<=…)| ◐ Waiting", match["title"], maxsplit=1)[0]
        start = glyph_x + match.start("title")
        columns.add(start)
        for x in range(start, start + len(title)):
            assert grid[y][x][1]["fg"] == palette[role], (view, text, x, role, grid[y][x][1])
        rows += 1
    assert len(columns) == 1, (view, columns, group, lines[:14])
    assert rows >= 4, (view, rows)
    if divider is not None:
        labels = set()
        for y, line in enumerate(lines):
            for label, role in RAIL_STATUS_ROLES.items():
                if (x := line.find(label, divider)) >= 0:
                    labels.add(label)
                    for cx in range(x, x + len(label)):
                        assert grid[y][cx][1]["fg"] == palette[role], (view, line, label, role)
        assert labels == RAIL_STATUS_ROLES.keys(), (labels, lines)


FLOW_GLYPH_ROLES = {"●": "success", "◐": "needs", "◇": "attention", "✓": "progress"}
FLOW_ROW = re.compile(r"^(?P<glyph>[◐●◇✓]) (?P<id>[A-Z]+-[A-Z]+-\d+) +(?P<title>.*?) +(?P<project>[A-Z0-9]+) (?P<state>[◐●◇✓] (?:Running|Waiting|Paused|Closed)) +(?P<budget>→\S+|(?P<used>\d+)(?:/\d+)?r|—)$")
PROJECT_ROW = re.compile(r"^(?P<key>\[[A-Z0-9]+\]) (?P<name>\S+) +(?P<path>\S+) +(?P<counts>\d+ open · +\d+ dec · +\d+ flows?)$")


def check_flow_roles(view, grid, palette):
    """Flow rows paint glyph and state in the flow role, IDs and project keys as Ident, budget as Text and Muted (S5)."""
    lines = ["".join(ch for ch, _ in row) for row in grid]
    rows = 0
    uncapped = False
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
        if used := match["used"]:
            suffix = match["budget"][len(used):]
            check(used, budget_x, "text", True)
            check(suffix, budget_x + len(used), "muted")
            uncapped |= suffix == "r"
        else:
            check(match["budget"], budget_x, "muted")
        rows += 1
    assert rows >= 3, (view, rows)
    assert uncapped, (view, lines)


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

    if view in ("timeline", "timeline-details") and width >= 100:
        assert any(line[:1] == "▌" for line in lines), lines
    if view == "tree":
        assert ("4 Tasks" if width == 80 else "4 Tasks  5 Flows  6 Files") in lines[1], lines
        assert "Open  All  Archived" in lines[1] and "f filter" not in lines[1], lines
    if view in ("tree", "tree-filter") and palette:
        check_tree_roles(view, grid, palette)
    if view == "all-flows" and palette and width >= 100:
        check_flow_roles(view, grid, palette)
    if view == "all-projects" and palette and width >= 100:
        check_project_roles(view, grid, palette)
    if view=="all-flows":
        rows = [line.split("│")[0] for line in lines if re.search(r"[◐●◇✓] [A-Z]+-[A-Z]+-\d+",line.split("│")[0])]
        assert rows and all(len(row.rstrip())<=width for row in rows),lines
    if view=="needs":
        assert "── DECISIONS ──" in "\n".join(lines),lines
        if palette and width >= 100:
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
    elif view == "offline" and width >= 100:
        assert any("Ori daemon is not reachable." in line for line in lines),lines
        assert any("No data loaded yet." in line for line in lines),lines


TASK_TIMELINES = {"task-timeline", "task-timeline-note", "task-timeline-note-details"}
WORK_RECORDS = {"task-link", "task-note"}
TIMELINES = TASK_TIMELINES | {"timeline", "timeline-details", "timeline-flow", "timeline-filter-logs-applied"}


def check_record_fill(view, grid, is_fill, where):
    """T8. Locate the record by its content, independently of the selection marks."""
    if view in ("timeline-filter", "timeline-filter-logs"):
        assert not any(is_fill(style) for row in grid[TOP_ROWS:] for _, style in row), where
        return
    if view not in TIMELINES | WORK_RECORDS | {"search", "tags-search", "decision-history-details", "file-revision"}:
        return
    lines = ["".join(ch for ch, _ in row) for row in grid]
    width = len(lines[0])
    left, right = 2, width - 2
    if view in TIMELINES:
        if view not in TASK_TIMELINES:
            left, right = 0, len(lines[TOP_ROWS].split("│", 1)[0])
        first = next(y for y, line in enumerate(lines) if re.match(r"(?:\d\d:\d\d|—) ", line[left + 1:]))
    elif view == "decision-history-details":
        first = next(y for y, line in enumerate(lines) if "Technical details" in line) - 1
    elif view in ("search", "tags-search"):
        border = next(line for line in lines if "┌ Search" in line)
        left, right = border.index("┌ Search") + 4, border.index("┐", border.index("┌ Search")) - 2
        first = next(y for y, line in enumerate(lines) if "── Tasks & decisions (" in line) + 1
        assert re.match(r"[A-Z]+-[A-Z]+-\d+ ", lines[first][left + 1:]), (where, lines[first])
    elif view == "file-revision":
        left = 1
        first = next(y for y, line in enumerate(lines) if re.match(r"  r\d+ · sha256:", line[left + 1:]))
    else:
        left = 1
        heading = "Links  1" if view == "task-link" else "Notes  1"
        first = next(y for y, line in enumerate(lines) if line[2:].startswith(heading)) + 1
        if "│" in lines[first]:
            right = lines[first].index("│") - 2

    end = first + 1
    if view == "file-revision":
        while lines[end][left + 1:right].strip() and not re.match(r"  r\d+ · ", lines[end][left + 1:right]):
            end += 1
    else:
        # An empty paragraph belongs to the entry only if another indented line follows.
        while end < len(lines) - 1:
            text = lines[end][left + 1:right]
            if not text.strip():
                text = lines[end + 1][left + 1:right]
            if not text.startswith("  ") or not text.strip():
                break
            end += 1
    if view.endswith("details"):
        assert any("Recorded " in line[left:right] for line in lines[first + 1:end]), (where, lines)
    if view in WORK_RECORDS | {"tags-search", "task-timeline-note"}:
        assert end > first + 1, (where, lines)
    for y, row in enumerate(grid[TOP_ROWS:], TOP_ROWS):
        selected = first <= y < end
        bars = [x for x, (glyph, _) in enumerate(row) if glyph == SELECTION_BAR]
        fill = [x for x, (_, style) in enumerate(row) if is_fill(style)]
        assert bars == ([left] if selected else []), (where, y, bars, first, end, lines[y])
        assert fill == (list(range(left + 1, right)) if selected else []), (where, y, fill, left, right)


def scrimmed(theme):
    """The colour a modal scrim turns an RGB value into under the theme."""
    overlay, percent = SCRIMS[theme]
    return lambda rgb: tuple((v * (100 - percent) + over * percent + 50) // 100 for v, over in zip(rgb, overlay))


def check_contrast(theme, view, grid, where, observed):
    """Every cell of an RGB capture maps to a palette role, meets its ratio, and the scrimmed backdrop carries scrimmed colours; returns the selection bars."""
    palette = PALETTES[theme]
    check_record_fill(view, grid, lambda style: style["bg"] == palette["selection"], where)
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
                separator = glyph == HINT_SEPARATOR and 0 < x < len(row) - 1 and row[x - 1][0] == row[x + 1][0] == " "
                assert glyph in FAINT_GLYPHS or separator, f"{where} {x},{y}: faint is for rules and hint separators, found {glyph!r}"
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
    bars = check_contrast(theme, view, grid, where, observed)
    check_selection(view, bars, grid, where)
    if view == "tree-filter":
        phrase = "Release the harbour"
        line = next(row for row in grid if phrase in "".join(glyph for glyph, _ in row))
        start = "".join(glyph for glyph, _ in line).index(phrase)
        assert all(style["fg"] == palette["muted"] for _, style in line[start:start + len(phrase)]), where


def check_selection(view, bars, grid, where):
    if view in SELECTABLE_VIEWS:
        assert bars, f"{where}: no selection bar"
    if view in ("needs", *DECISION_SELECTION_VIEWS, "decision-answered", "decision-written"):
        expected = int(view not in ("decision-answered", "decision-written"))
        assert bars == expected, (where, bars)
        focus_bars = int(view == "decision-written")
        assert sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == bars + focus_bars, where
    two_lines = view in ("project-files", "task-files", "task-log-populated")
    if view in T4_LISTS or two_lines:
        expected = 2 if two_lines else 1
        assert bars == sum(glyph == SELECTION_BAR for row in grid for glyph, _ in row) == expected, where
    elif view.startswith("task") and view not in TASK_TIMELINES | WORK_RECORDS:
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
    check_record_fill(view, grid, lambda style: style["reverse"], where)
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
    check_selection(view, bars, grid, where)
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
    phrase = {"form": "Colour draft", "search": "/ lantern", "register": "no-such-project"}.get(view)
    if phrase and (exact or any(phrase in line for line in text)):
        assert all(s["underline"] and not s["reverse"] for s in styles(phrase)), where
    if view == "needs":
        assert all(s["reverse"] and s["bold"] for s in styles("Needs you")), where
        needs_you, decisions = re.search(r"1 Needs you (\(\d+\))  2 Decisions (\(\d+\))", text[1]).groups()
        assert all(s["bold"] and s["reverse"] for s in styles(f"1 Needs you {needs_you}")), where
        assert all(s["bold"] and not s["dim"] and not s["reverse"] for s in styles_at(1, decisions)), where
