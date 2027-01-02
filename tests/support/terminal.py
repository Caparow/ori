"""Private tmux sessions, terminal captures and the common TUI fixture."""
from datetime import datetime, timedelta, timezone
import os
import re
import shutil
import subprocess
import time
from zoneinfo import ZoneInfo

from support import portal_fixture as portal
from support.daemon import Daemon, RESERVED_PORTS, start_daemon

OWNER = {"kind": "owner"}
SIZES = ((80, 24), (120, 36), (160, 48))
THEMES = ("terminal", "light", "dark")

TIMELINE_ZONE = "Europe/Kyiv"
RAIL_MIN_WIDTH = 100
TIMELINE_FILTER_HINT = "Ctrl+S apply"
CLICK_MODAL_TITLES = ("Search", "Commands", "Actions", "Remove link")
CHROME_ROWS = 2
PICKER_LAST_ROW_KEYS = ["Down"] * 30
TASK_SECTION_ROWS = 16


def ready_search(admin, fixture):
    project = fixture["projects"]["BCN"]
    name = fixture["artifacts"]["project"]["name"]

    def indexed():
        args = dict(project=project, text="lantern", mode="ranked", verbose=True, active_only=True)
        hits = admin.call("search_query", **args)["items"]
        keys = {hit.get("task_id") for hit in hits}
        ids = fixture["ids"]["BCN"]
        return ({ids["milestone"], ids["many_options"]} <= keys
                and any(hit.get("artifact") == name and hit.get("task_id") is None for hit in hits))

    poll(indexed, lambda: f"Search index missing a BCN lantern result or {name}")


def open_lantern_search(terminal, fixture):
    terminal.keys("/")
    terminal.wait_row("Best match", "closed shown")
    terminal.type("lantern")
    terminal.wait("/ lantern▏")
    terminal.wait_row(fixture["ids"]["BCN"]["milestone"], "Commission the lantern")
    terminal.wait(fixture["artifacts"]["project"]["name"])
    terminal.wait_row("Lantern drawings", "lantern.pdf")
    poll(lambda: any("Stored & linked files (" in line for line in terminal.screen().splitlines()), terminal.screen)


def seed(binary, directory, stack):
    cli = start_daemon(stack, binary, directory / "registry", os.environ, "--search-vectors", "usearch")
    port = int(cli[2])
    assert port not in RESERVED_PORTS, port
    admin = portal.Admin(cli)
    rows = portal.seed(admin, cli, directory, datetime.now(timezone.utc), False)
    rows["attention"] = {
        name: admin.call("project_status", project=path)["counts"]["attention"]
        for name, path in rows["projects"].items()
    }
    totals = admin.call("project_status", all=True)["counts"]
    rows["attention_total"], rows["open_decisions_total"] = totals["attention"], totals["open_decisions"]
    return cli, admin, rows


def unregistered_ledger(directory):
    """A folder holding an empty ledger no project registry knows, with `inner/x` below it."""
    orphan = directory / "orphan"
    (orphan / ".ori").mkdir(parents=True)
    (orphan / ".ori" / "ledger.db").write_bytes(b"")
    (orphan / "inner" / "x").mkdir(parents=True)
    return orphan


KYIV = ZoneInfo("Europe/Kyiv")


def day_heading(day, today):
    if day == today:
        return "Today"
    if day == today - timedelta(days=1):
        return "Yesterday"
    return day.strftime("%A %d %B").replace(" 0", " ")


def day_capture(capture):
    for _ in range(2):
        today = datetime.now(KYIV).date()
        screen = capture()
        if today == datetime.now(KYIV).date():
            return today, screen
    raise AssertionError("Date changed during both captures")


def newest_day_capture(terminal, admin, **scope):
    newest = admin.call("timeline", limit=1, **scope)["items"][0]
    day = datetime.fromisoformat(newest["recorded_at"]).astimezone(KYIV).date()
    today, capture = day_capture(lambda: terminal.ready(TIMELINE_ZONE, loaded=lambda s: "▌" in s))
    heading = day_heading(day, today)
    assert heading in plain_capture(capture), (heading, capture)
    return capture


def restart_same_port(binary, port, home, stack, *, vectors=True):
    assert int(port) not in RESERVED_PORTS and int(port) > 0, port
    options = ["--search-vectors", "usearch"] if vectors else []
    server = Daemon(stack, binary, home, os.environ, *options, port=port)
    assert server.cli[2] == str(port), port


def rail_columns(width):
    """T1: a third of the columns beside the divider, at least 38 and at most 60; none below 100 columns."""
    return min(max(round((width - 1) / 3), 38), 60) if width >= RAIL_MIN_WIDTH else 0


def poll(check, failure):
    deadline = time.monotonic() + 12
    while time.monotonic() < deadline:
        value = check()
        if value:
            return value

    raise AssertionError(failure())


class Terminal:
    def __init__(self, stack, directory, binary, port):
        self.directory,self.binary,self.port=directory,str(binary),str(port)
        self.observe = None
        program=os.environ.get("TUI_TMUX") or shutil.which("tui-tmux") or shutil.which("tmux")
        assert program,"Install tmux or set TUI_TMUX."
        self.control=[program,"-S",str(directory/"control.sock"),"-f",os.devnull]
        self.tm("new-session","-d","-s","ori","-c",str(directory),"-x","120","-y","40","sh","-c","read finished")
        stack.callback(self.tm, "kill-server")
        self.size = 120, 40
        self.launched = False
        self.home = directory / "terminal-home"
        self.home.mkdir(exist_ok=True)
        self.tm("set-option", "-s", "terminal-features", "*:RGB")
        stack.push(self.finish_on_exit)
        for option,value in [("status","off"),("remain-on-exit","on"),("default-terminal","tmux-256color"),("extended-keys","on"),("extended-keys-format","csi-u")]:
            self.tm("set-option","-g",option,value)
    def tm(self,*args):
        return subprocess.check_output([*self.control,*args],text=True,timeout=8)
    def resize(self,w,h):
        self.tm("resize-window","-x",str(w),"-y",str(h))
        self.size = w, h
    def restored(self):
        lines = [line.strip() for line in self.raw_screen().splitlines()]
        if "Terminal restored" not in lines:
            return False
        assert "Exit 0" in lines, lines
        return True

    def finish(self):
        if not self.launched:
            return
        if not self.restored():
            self.keys("C-c")
            poll(self.restored, lambda: "Terminal did not restore after Ctrl+C\n" + self.raw_screen())
        self.launched = False

    def finish_on_exit(self, exc_type, exc, traceback):
        try:
            self.finish()
        except Exception as cleanup_error:
            if exc is None:
                raise
            exc.add_note(f"Terminal cleanup failed: {cleanup_error}")
    def launch(self,project=None,theme="terminal",port=None,cwd=None,variables=None):
        """Start the TUI in a fixed environment; `theme` None leaves out --theme, and `variables` adds to the environment or, with None, removes from it."""
        self.finish()
        target = int(port or self.port)
        assert target not in RESERVED_PORTS and target > 0, target
        args=[self.binary,"--port",str(target)]
        if project is not None:args+=["--project",str(project)]
        args+=["tui",*(["--theme",theme] if theme is not None else [])]
        environment = {"HOME": str(self.home), "ORI_HOME": str(self.home / "ori"),
                       "PATH": os.environ["PATH"], "TERM": "tmux-256color", "TZ": "Europe/Kyiv",
                       "LANG": "en_US.UTF-8", "ORI_ANIMATION": os.environ.get("ORI_ANIMATION", "off")}
        if theme != "terminal":
            environment["COLORTERM"] = "truecolor"
        if profile:=os.environ.get("LLVM_PROFILE_FILE"):environment["LLVM_PROFILE_FILE"]=profile
        environment.update(variables or {})
        env = [f"{name}={value}" for name, value in environment.items() if value is not None]
        shell='old=$(stty -g); "$@"; result=$?; echo "Exit $result"; test "$old" = "$(stty -g)" && echo "Terminal restored"; read finished; exit "$result"'
        self.tm("respawn-pane","-k","-c",str(cwd or self.directory),"env","-i",*env,"sh","-c",shell,"ori-tui",*args)
        self.launched = True
    def raw_screen(self):
        return self.tm("capture-pane", "-p", "-N")

    def frame(self, matches, failure, *, plain=True):
        previous = None

        def capture():
            nonlocal previous
            ansi = self.tm("capture-pane", "-p", "-e", "-N")
            stable = ansi == previous
            previous = ansi
            if self.observe:
                self.observe(plain_capture(ansi))
            if stable:
                screen = plain_capture(ansi)
                lines = screen.splitlines()
                width, height = self.size
                if len(lines) != height or not lines[0].strip() or not lines[-1].strip():
                    return None
                if any(label in screen for label in ("Loading…", "Loading task…", "Loading tasks…")):
                    return None
                # A previous footer can survive while the new rail is only partly painted.
                if "│ RECENT EVENTS" in screen:
                    divider = width - rail_columns(width) - 1
                    modal = any(re.search(r"┌ \S", row[:divider]) for row in lines[CHROME_ROWS:-1])
                    if any(not (any(mark in row for mark in "│┌└") if modal else row[divider:][:1] in tuple("│┌└┐┘─")) for row in lines[CHROME_ROWS:-1]):
                        return None
                if matches(screen):
                    return screen if plain else ansi

        return poll(capture, lambda: failure + "\n" + plain_capture(previous))

    def screen(self):
        return self.frame(lambda s: True, "Incomplete frame")

    def wait(self, text):
        return self.frame(lambda s: text in s, f"Missing {text!r}")

    def gone(self, text):
        return self.frame(lambda s: text not in s, f"Still showing {text!r}")

    def keys(self,*args):self.tm("send-keys",*args)
    def type(self,text):self.tm("send-keys","-l","--",text)
    def filter_tasks(self,text):
        self.keys("f")
        self.wait("apply filters")
        self.type(text)
        self.keys("C-s")
    @staticmethod
    def modal_bounds(screen, title):
        lines=screen.splitlines()
        for y,line in enumerate(lines):
            marker=f"┌ {title}"
            if marker in line:
                x=line.index(marker)
                right=line.index("┐",x)
                bottom=next(i for i in range(y+1,len(lines))
                            if len(lines[i])>right and lines[i][x]=="└" and lines[i][right]=="┘")
                return x,y,right,bottom
        return None

    @staticmethod
    def row_pattern(text, *, task_row=False):
        if task_row:
            return re.compile(rf"(?:^|│) *▌? *[?■◐◇✓○✕●◌]? *({re.escape(text)}) +\S")
        return re.compile(rf"(?<!\w)({re.escape(text)})(?!\w)")

    def click(self, text, *, task_row=False):
        target = self.row_pattern(text, task_row=task_row)

        def position():
            screen = self.screen()
            bounds = next((rect for title in CLICK_MODAL_TITLES
                           if (rect := self.modal_bounds(screen, title))), None)
            rows = list(enumerate(screen.splitlines()))
            for y, line in rows[CHROME_ROWS:] + rows[:CHROME_ROWS]:
                if bounds:
                    x, top, right, bottom = bounds
                    if not top < y < bottom:
                        continue
                    if match := target.search(line[x + 1:right]):
                        return y, x + 1 + match.start(1)
                elif match := target.search(line):
                    return y, match.start(1)
            return None

        self.click_at(*poll(position, self.screen))

    def click_at(self, y, x):
        for suffix in ("M", "m"):
            packet = f"\x1b[<0;{x+1};{y+1}{suffix}".encode()
            self.tm("send-keys", "-H", *[f"{b:02x}" for b in packet])

    def open_row(self, text, *, task_row=False):
        target = self.row_pattern(text, task_row=task_row)

        def position(*, selected=False):
            rows = self.screen().splitlines()
            from_right = rail_columns(self.size[0]) + 1
            divider = from_right if self.size[0] >= RAIL_MIN_WIDTH and any(
                line[-from_right:-from_right + 1] == "│" for line in rows[CHROME_ROWS:CHROME_ROWS + 2]) else 0
            for y in range(CHROME_ROWS, len(rows) - 1):
                line = rows[y][:-divider] if divider else rows[y]
                if re.match(r"^ ── (?:PREVIEW|FLOW|EVENT) (?:· |──)", line):
                    break
                if match := target.search(line):
                    start = match.start(1)
                    left = line.rfind("│", 0, start) + 1 if "┌ TASK" in rows[CHROME_ROWS] else 0
                    active = "▌" in line[left:start + 1]
                    if active or not selected:
                        return y, start, active
            return None

        y, x, active = poll(position, self.screen)
        if not active:
            self.click_at(y, x)
            y, x, _ = poll(lambda: position(selected=True), self.screen)
        self.click_at(y, x)

    def wheel(self, text, *, down):
        lines = self.wait(text).splitlines()
        y = next(i for i, line in enumerate(lines) if text in line)
        x = lines[y].index(text)
        button = 65 if down else 64
        packet = f"\x1b[<{button};{x+1};{y+1}M".encode()
        self.tm("send-keys", "-H", *[f"{byte:02x}" for byte in packet])

    def paste(self,text):
        fixture=self.directory/"paste.txt";fixture.write_text(text)
        self.tm("load-buffer","-b","fixture",str(fixture))
        self.tm("paste-buffer","-p","-r","-d","-b","fixture")
    def decisions_ready(self, *, plain=False):
        return self.ready("oldest first", plain=plain, loaded=lambda s: "▌" in s and "Open  Answered  All" in s.splitlines()[1])

    def project_ready(self, *, plain=False):
        return self.ready("Release the harbour beacon", "", plain=plain, loaded=loaded_project)

    def ready(self, heading, hint="", *, plain=False, loaded=None):
        def matches(screen):
            footer = screen.splitlines()[-1]
            return (heading in screen and hint in footer and (hint or not footer.lstrip().startswith("✓"))
                    and (loaded is None or loaded(screen)))
        return self.frame(matches, f"Missing {heading!r} and {hint!r}", plain=plain)

    def selected_row(self, screen):
        width = self.size[0]
        rail = rail_columns(width)
        end = width - rail - 1 if rail else width
        return next((line[:end] for line in screen.splitlines()
                     if re.search(r"(?:^|│) *▌", line[:end])), None)

    def select_row(self, matches, limit, *, first=None):
        """Move from Home and wait for a distinct selected row after each Down."""
        self.keys("Home")
        row = poll(lambda: line if (line := self.selected_row(self.screen())) and (not first or first(line)) else None, self.screen)
        for index in range(limit):
            if matches(row):
                return
            if index + 1 < limit:
                self.keys("Down")
                row = poll(lambda: new if (new := self.selected_row(self.screen())) and new != row else None, self.screen)
        raise AssertionError(self.screen())

    def wait_row(self, *needles, footer="", full_screen=False):
        patterns = [self.row_pattern(text) for text in needles if TASK_ID.fullmatch(text)]

        def matches(line):
            return all(needle in line for needle in needles) and all(p.search(line) for p in patterns)

        screen = self.frame(
            lambda s: footer in s.splitlines()[-1] and any(map(matches, s.splitlines())),
            f"Missing row {needles!r} with footer {footer!r}",
        )
        return screen if full_screen else next(filter(matches, screen.splitlines()))


def project_picker(screen):
    return "All projects" in screen and re.search(r"^ *▌ *[A-Z]+\d*\b(?!-)", screen, re.M)


def loaded_project(screen):
    return re.search(r"\d+/\d+\+?", screen.splitlines()[-1]) or "No open tasks." in screen


def plain_capture(ansi):
    return re.sub(r"\x1b\[[0-9;:]*m", "", ansi)


def select_link(terminal, peer):
    screen = terminal.screen()
    if not terminal.selected_row(screen):
        terminal.keys("Home")
        screen = terminal.frame(terminal.selected_row, "Missing selection")
    target = re.compile(rf"▌ {re.escape(peer)} · (?:Blocked by|Blocks|Relates to|Duplicates|Duplicated by)\b")
    for _ in range(55):
        row = terminal.selected_row(screen)
        if target.search(row):
            return
        terminal.keys("Down")
        screen = terminal.frame(lambda s: (new := terminal.selected_row(s)) and new != row,
                                f"Selection stopped before link to {peer}")
    raise AssertionError(screen)


def check_capture(screen, fixture, width, *, technical=False):
    assert all(len(line) <= width for line in screen.splitlines()), screen
    if not technical:
        assert not re.search(r"\d{4}-\d\d-\d\dT\d\d:\d\d(?::\d\d(?:\.\d+)?)?Z", screen), screen
        assert not re.search(r"\(?session\b|-session-", screen, re.I), screen
        for field, length in (("eventIds", None), ("sha256", 12), ("sessions", 6)):
            for value in fixture["known"][field]:
                shown = screen
                if field == "sha256":
                    shown = "\n".join(line for line in screen.splitlines() if not line.lstrip().startswith("SHA-256 "))
                assert value[:length] not in shown, (field, screen)
    assert not re.search(rf"\([^\n)│┌└]*…|\d{{1,2}}:\d{{2}}…|{AGE}…", screen), screen
    assert not re.search(r'\b[a-z_]+=\S|"[a-z_]+":|\{"', screen), screen
    fields = screen
    if technical:
        fields = "\n".join(line for line in screen.splitlines()
                           if not re.match(r"^\s*r\d+ · ", line))
    assert not re.search(r"^\s*▌?\s*(?:created_at|parent)(?:[ :]|$)", fields, re.M), screen
    assert not re.search(r"\d+ [A-Z][a-z]{2} \d{4} \d{2}:\d{2} \(", screen), screen
    assert "Type to filter commands" not in screen and "/tool" not in screen, screen
    assert_no_question_writes(screen)


def check_file_detail(screen, receipt, width):
    """H7.12 requires these fields without opening technical details."""
    joined = "".join(screen.split())
    assert re.search(r"[0-9a-f]{64}", joined), f"H7.12: no full SHA-256 at {width}"
    assert any(line.lstrip().startswith("Revision ") for line in screen.splitlines()), "H7.12: no revision row"
    assert "SHA-256" + receipt["sha256"] in joined, screen
    assert re.search(rf"^ *Revision +r{receipt['revision']} *$", screen, re.M), screen
    assert any(line.split() == ["SHA-256", receipt["sha256"]] for line in screen.splitlines()), screen


def check_task_controls(screen, *, menu=False):
    controls = screen if menu else screen.splitlines()[-1]
    for label in ("Start flow", "Pause", "Await", "Resume", "Close flow",
                  "Store file", "Link file", "Replace", "Remove file", "Open reference"):
        assert label not in controls, (label, screen)


def timeline_row(actor, action, task):
    return re.compile(rf"\b{re.escape(actor)} +{re.escape(action)} {re.escape(task)}(?![\w-])")


TASK_ID = re.compile(r"[A-Z]+\d*-[A-Z]+-\d+")
TASK_ROW = re.compile(r"^\s*▌?\s*[?■◐◇✓○✕●◌]?\s*([A-Z]+-[A-Z]+-\d+) +\S")
AGE = r"(?:\d+(?:[smhd]| min| h| d) ago|just now)"


def needs_rows(screen):
    rows = [line.split("│", 1)[0] for line in screen.splitlines()]
    return [(match[1], line) for line in rows if (match := TASK_ROW.match(line))]


def assert_no_question_writes(screen):
    assert not re.search(r"\bAsk\b|Edit question|\bReopen\b|Related actions", screen), screen
