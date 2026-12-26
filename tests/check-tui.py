#!/usr/bin/env python3
"""Exercise Ori through a real private tmux PTY, including actual mouse bytes and terminal cleanup."""
from contextlib import ExitStack
from datetime import datetime, timedelta, timezone
from zoneinfo import ZoneInfo
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from queue import SimpleQueue
from threading import Thread
import base64
import json
import re
import os
from pathlib import Path
import runpy
import signal
import shutil
import socket
import subprocess
import sys
import tempfile
import time

from ori_api.ori.api.StatusService_Client import StatusServiceClient
from ori_api.ori.api.statusservice.settings.In import In as Settings
from support.rpc import client

SUPPORT = Path(__file__).parent / "support"
portal = runpy.run_path(str(SUPPORT / "portal_fixture.py"))
start_daemon = portal["start_daemon"]
OWNER = {"kind": "owner"}
SIZES = ((80, 24), (120, 36), (160, 48))
THEMES = ("terminal", "light", "dark")

TOAST_SECONDS = 5
MAX_HISTORY_PAGES = 30
IMPORTED_HISTORY = "Imported from the previous tracker"
TIMELINE_ZONE = "Europe/Kyiv"
RAIL_DIVIDER_FROM_RIGHT = 41
TIMELINE_FILTER_HINT = "ctrl-s apply"
LOAD_OLDER = "↓ more events · ] load older"
RESERVED_PORTS = portal["RESERVED_PORTS"]
CLICK_MODAL_TITLES = ("Search", "Commands", "Actions", "Remove link")
CHROME_ROWS = 2
PICKER_LAST_ROW_KEYS = ["Down"] * 30
PAGE_SIZE = 25


REMOVED_IDENTIFIERS = (
    "Mode::Palette", "pub fn palette(&mut self)", "const COMMANDS:", "Query::Commands",
    "Query::Tool", "Query::OpenReference", "Query::Inspector", "InspectorTab", "fn add_option",
    "Hit::Option", "pub is_decision: bool", "select_record_type", "Hit::RecordType", "Form::build",
    '"reopen-question"', '"Browse the operation registry"',
)
REMOVED_WRITE_COMMANDS = (
    ("task", "add"), ("task", "update"), ("task", "reopen"),
    ("flow", "start"), ("flow", "pause"), ("flow", "await"), ("flow", "resume"), ("flow", "close"),
    ("artifact", "add"), ("artifact", "link"), ("artifact", "remove"),
)


def check_removals_and_docs(binary):
    root = Path(__file__).resolve().parent.parent
    matches = []
    for path in sorted((root / "src").rglob("*")):
        if path.is_file():
            data = path.read_bytes()
            matches.extend((identifier, path.relative_to(root)) for identifier in REMOVED_IDENTIFIERS
                           if identifier.encode() in data)
    assert not matches, "\n".join(f"{identifier} in {path}" for identifier, path in matches)
    check_tui_docs(root, binary)


def check_tui_docs(root, binary):
    readme = (root / "README.md").read_text()
    tui = readme.split("\n### Terminal\n", 1)[1].split("\n#", 1)[0]
    required = (
        "`v` and `V`", "Tab and Shift-Tab", "Ctrl-S to record a written answer", "└",
        "ori task add --type decision", "`--if-revision`",
        "ori artifact remove report.txt --task BCN-T-3 --if-revision 2",
        "Terminals configured to treat East Asian ambiguous-width characters as wide are unsupported.",
        "`ORI_ANIMATION=off`", "`[◐]`", "glow",
        *"○◐◓◑◒●◌◇▌█▾▸·…←→↑↓─│├▒▏•■—“”�░‹›↵✓✕",
    )
    for text in required:
        assert text in tui, f"Missing from the README TUI paragraph: {text!r}"
    for text in "‖◆":
        assert text not in tui, f"Retired glyph in the README TUI paragraph: {text!r}"
    development = (root / "docs/development.md").read_text()
    for suite in ("check-tui.py", "check-tui-workflows.py", "check-tui-colors.py", "check-flow-history.py"):
        assert f"[{suite}]" in development, f"Missing from docs/development.md: {suite}"
    for group, subcommand in REMOVED_WRITE_COMMANDS:
        command = f"ori {group} {subcommand}"
        assert command in tui, f"Missing from the README TUI paragraph: {command}"
        subprocess.run([binary, group, subcommand, "--help"], check=True, capture_output=True, timeout=10)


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
    admin = portal["Admin"](cli)
    rows = portal["seed"](admin, cli, directory, datetime.now(timezone.utc), False)
    rows["attention"] = {
        name: admin.call("project_status", project=path)["counts"]["attention"]
        for name, path in rows["projects"].items()
    }
    rows["attention_total"] = admin.call("project_status", all=True)["counts"]["attention"]
    return cli, admin, rows


def unregistered_ledger(directory):
    """A folder holding an empty ledger no project registry knows, with `inner/x` below it."""
    orphan = directory / "orphan"
    (orphan / ".ori").mkdir(parents=True)
    (orphan / ".ori" / "ledger.db").write_bytes(b"")
    (orphan / "inner" / "x").mkdir(parents=True)
    return orphan


def all_items(admin, operation, **arguments):
    """Every item of a paged read, following next_cursor."""
    items = []
    cursor = None
    while True:
        page = admin.call(operation, **arguments, limit=PAGE_SIZE, **({"cursor": cursor} if cursor else {}))
        items.extend(page["items"])
        cursor = page.get("next_cursor")
        if not cursor:
            return items


KYIV = ZoneInfo("Europe/Kyiv")


def day_heading(day, today):
    if day == today:
        return "Today"
    if day == today - timedelta(days=1):
        return "Yesterday"
    return day.strftime("%A %d %B").replace(" 0", " ")


def newest_day_heading(admin, **scope):
    """The heading the timeline gives the day of the newest event in scope now; the clock may have passed midnight since the seeding."""
    newest = admin.call("timeline", limit=1, **scope)["items"][0]
    return day_heading(datetime.fromisoformat(newest["recorded_at"]).astimezone(KYIV).date(), datetime.now(KYIV).date())


def badge_label(fixture, name):
    return f"{name}({fixture['attention'][name]})"


def restart_same_port(binary, port, home, stack, *, vectors=True):
    assert int(port) not in RESERVED_PORTS and int(port) > 0, port
    options = ["--search-vectors", "usearch"] if vectors else []
    daemon = subprocess.Popen(
        [binary, "--port", str(port), "serve", *options],
        env=dict(os.environ, ORI_HOME=str(home)),
        stderr=subprocess.PIPE, text=True,
    )

    def stop():
        if daemon.poll() is None:
            daemon.send_signal(signal.SIGINT)
            daemon.wait(timeout=10)
        daemon.stderr.close()

    stack.callback(stop)
    line = daemon.stderr.readline()
    assert f"127.0.0.1:{port}/" in line, line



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
        program=os.environ.get("TUI_TMUX") or shutil.which("tui-tmux") or shutil.which("tmux")
        assert program,"Install tmux or set TUI_TMUX."
        self.control=[program,"-S",str(directory/"control.sock"),"-f",os.devnull]
        self.tm("new-session","-d","-s","ori","-c",str(directory),"-x","120","-y","40","sh","-c","read finished")
        stack.callback(subprocess.run,[*self.control,"kill-server"],capture_output=True)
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
    def finish(self):
        if not self.launched:
            return
        def restored():
            return any(line.strip() == "Terminal restored" for line in self.raw_screen().splitlines())
        if not restored():
            self.keys("C-c")
            poll(restored, lambda: "Terminal did not restore after Ctrl-C\n" + self.raw_screen())
        self.launched = False
    def finish_on_exit(self, exc_type, exc, traceback):
        try:
            self.finish()
        except Exception as cleanup_error:
            if exc is None:
                raise
            exc.add_note(f"Terminal cleanup failed: {cleanup_error}")
    def launch(self,project=None,theme="terminal",port=None,cwd=None):
        self.finish()
        target = int(port or self.port)
        assert target not in RESERVED_PORTS and target > 0, target
        args=[self.binary,"--port",str(target)]
        if project is not None:args+=["--project",str(project)]
        args+=["tui","--theme",theme]
        env = ["HOME=" + str(self.home), "ORI_HOME=" + str(self.home / "ori"),
               "PATH=" + os.environ["PATH"], "TERM=tmux-256color", "TZ=Europe/Kyiv",
               "LANG=en_US.UTF-8", "ORI_ANIMATION=" + os.environ.get("ORI_ANIMATION", "off")]
        if theme != "terminal":
            env.append("COLORTERM=truecolor")
        if profile:=os.environ.get("LLVM_PROFILE_FILE"):env.append("LLVM_PROFILE_FILE="+profile)
        shell='old=$(stty -g); "$@"; result=$?; test "$old" = "$(stty -g)" && echo "Terminal restored"; read finished; exit "$result"'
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
                    divider = width - RAIL_DIVIDER_FROM_RIGHT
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
            divider = RAIL_DIVIDER_FROM_RIGHT if self.size[0] >= 110 and any(
                line[-RAIL_DIVIDER_FROM_RIGHT:-RAIL_DIVIDER_FROM_RIGHT + 1] == "│" for line in rows[CHROME_ROWS:CHROME_ROWS + 2]) else 0
            for y in range(CHROME_ROWS, len(rows) - 1):
                line = rows[y][:-divider] if divider else rows[y]
                if re.match(r"^ ── (?:PREVIEW|FLOW|EVENT) · ", line):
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

    def wait_row(self, *needles, footer="", full_screen=False):
        def matches(line):
            return all(needle in line for needle in needles)

        screen = self.frame(
            lambda s: footer in s.splitlines()[-1] and any(map(matches, s.splitlines())),
            f"Missing row {needles!r} with footer {footer!r}",
        )
        return screen if full_screen else next(filter(matches, screen.splitlines()))


def project_picker(screen):
    return "All projects" in screen and re.search(r"^ *▌ *[A-Z]+\d*\b(?!-)", screen, re.M)


def loaded_project(screen):
    return re.search(r"\d+ shown · (?:open|all|archived)", screen.splitlines()[-1]) or "No open tasks." in screen


def plain_capture(ansi):
    return re.sub(r"\x1b\[[0-9;:]*m", "", ansi)


def select_link(terminal, peer):
    screen = terminal.screen()
    if "▌" not in screen:
        terminal.keys("Home")
        screen = terminal.wait("▌")
    target = re.compile(rf"▌ *(?:blocked by|blocks|relates to|duplicates) {re.escape(peer)}\b", re.I)
    for _ in range(55):
        if target.search(screen):
            return
        terminal.keys("Down")
        screen = terminal.frame(lambda s: s != screen and "▌" in s, f"Selection stopped before link to {peer}")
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
    assert not re.search(r"\([^\n)│┌└]*…|\d{1,2}:\d{2}…|\d+[smhd] ago…|just now…", screen), screen
    assert not re.search(r'\b[a-z_]+=\S|"[a-z_]+":|\{"', screen), screen
    fields = screen
    if technical:
        fields = "\n".join(line for line in screen.splitlines()
                           if not re.match(r"^\s*r\d+ · ", line))
    assert not re.search(r"^\s*▌?\s*(?:created_at|parent)(?:[ :]|$)", fields, re.M), screen
    assert not re.search(r"\d+ [A-Z][a-z]{2} \d{4} \d{2}:\d{2} \(", screen), screen
    assert "Type to filter commands" not in screen and "/tool" not in screen, screen
    assert_no_question_writes(screen)


def check_task_controls(screen, *, menu=False):
    controls = screen if menu else screen.splitlines()[-1]
    for label in ("Start flow", "Pause", "Await", "Resume", "Close flow",
                  "Store file", "Link file", "Replace", "Remove file", "Open reference"):
        assert label not in controls, (label, screen)


def find_task_timeline_row(terminal, *needles):
    screen = terminal.wait_row("▌", ":", full_screen=True)
    first = next(line for line in screen.splitlines() if "▌" in line)
    for _ in range(MAX_HISTORY_PAGES):
        for _ in range(26):
            if any(all(needle in line for needle in needles) for line in screen.splitlines()):
                return screen, first
            if LOAD_OLDER in screen:
                terminal.keys("]")
                screen = poll(lambda: s if re.search(r"↓ \d+ more events", s := terminal.screen()) else None,
                              terminal.screen)
                break
            before = screen
            terminal.keys("Down")
            screen = poll(lambda: s if (s := terminal.screen()) != before else None, terminal.screen)
    raise AssertionError(f"Missing timeline row {needles!r}\n{screen}")


def check_task_layers(terminal, fixture, admin):
    project = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]
    terminal.resize(120, 40)
    admin.call("task_log", project=project, task=ids["root"], text="Release checklist reviewed.", author=OWNER)
    task = admin.call("task_show", project=project, task=ids["root"])
    counts = task["counts"]
    decisions = all_items(admin, "task_decisions", project=project, task=ids["root"], state="any")
    files = all_items(admin, "artifact_list", project=project, task=ids["root"])
    terminal.launch(project=project)
    terminal.open_row(task["title"])
    screen = terminal.wait_row(
        "Work", f"Decisions {len(decisions)}", f"Files {len(files)}  Log",
        f"Log {counts['logs']}", "Flow", "Timeline", full_screen=True,
    )
    check_task_controls(screen)
    terminal.keys("BTab")
    wait_title = admin.call("task_show", project=project, task=ids["wait_child"])["title"]
    screen, first = find_task_timeline_row(terminal, "is waiting for a reply on", ids["wait_child"], wait_title)
    check_capture(screen, fixture, 120)
    check_task_controls(screen)
    if first not in screen.splitlines():
        terminal.keys("Home")
        terminal.wait_row(first.strip())
    terminal.keys("i")
    terminal.wait("Recorded ")
    terminal.keys("i")
    terminal.gone("Recorded ")
    terminal.keys("Escape")
    terminal.project_ready()
    terminal.launch(project=project)
    terminal.project_ready()
    leaf_id = ids["chain"][-1]
    terminal.filter_tasks(leaf_id)
    leaf = admin.call("task_show", project=project, task=leaf_id)
    terminal.wait_row("▌", leaf_id, leaf["title"])
    terminal.open_row(leaf["title"])

    def leaf_task():
        screen = terminal.screen()
        lines = screen.splitlines()
        if any("…" in line and leaf["parent_title"] in line for line in lines):
            for line in lines:
                if "Work" in line and "Decisions" in line:
                    return screen, line

    for width, height in SIZES:
        terminal.resize(width, height)
        screen, tabs = poll(leaf_task, terminal.screen)
        assert "Log" not in tabs and "Flow" not in tabs, screen
        assert leaf["root"]["title"] not in screen, screen
        check_capture(screen, fixture, width)
    terminal.keys("a")
    check_task_controls(terminal.wait("Edit fields"), menu=True)
    terminal.keys("Escape")
    terminal.gone("Edit fields")
    terminal.keys("?")
    check_task_controls(terminal.ready("Keys", "esc close", plain=True), menu=True)
    terminal.keys("End")
    check_task_controls(terminal.wait("ctrl-c"), menu=True)
    terminal.keys("Left")
    terminal.gone("ctrl-c")
    terminal.keys("Left")
    terminal.wait("1 match")
    terminal.keys("Right")
    terminal.wait("Work")
    terminal.keys("Left")
    terminal.wait("1 match")


def check_shell(terminal, fixture):
    for width, height in SIZES:
        terminal.resize(width, height)
        terminal.launch()
        screen = terminal.ready("Which lamp supplier", plain=True)
        assert TIMELINE_ZONE not in screen.splitlines()[1], screen
        assert "ori tui · :" not in screen.splitlines()[1], screen
        assert not re.search(r" / [A-Z ]+  ·|\b\d+ rows\b|f filter", screen.splitlines()[1]), screen
        assert f"Needs you {fixture['attention_total']}" in screen.splitlines()[1], screen
        for badge in ("[All Projects]", *(badge_label(fixture, name) for name in ("ATL", "ATL2", "BCN")), "HRB"):
            assert badge in screen.splitlines()[0], screen
        check_capture(screen, fixture, width)
    for width in (109, 110, 149, 150):
        terminal.resize(width, 40)
        screen = terminal.frame(lambda s: ("RECENT EVENTS" in s) == (width >= 110), "Responsive preview")
        terminal.keys("Tab")
        terminal.wait(f"[{badge_label(fixture, 'ATL')}]")
        terminal.keys("?")
        terminal.wait("esc close · ↑↓ scroll")
        terminal.keys("Escape")
        terminal.gone("esc close · ↑↓ scroll")
        terminal.keys("BTab")
        terminal.wait("Which lamp supplier")
        if width == 109:
            terminal.keys("P")
            terminal.frame(project_picker, "Missing focused project")
            terminal.keys("Escape")
            terminal.wait("Which lamp supplier")
    for width in (33, 41):
        terminal.resize(width, 24)
        needs_you = f"Needs you {fixture['attention_total']}"
        screen = terminal.wait(needs_you)
        assert needs_you in screen.splitlines()[1], screen
    terminal.resize(140, 40)
    terminal.wait("── PREVIEW")
    terminal.keys("d")
    terminal.ready("Which lamp supplier", "d show details", loaded=lambda s: "── PREVIEW" not in s)
    terminal.keys("Enter")
    terminal.wait("Options  2")
    terminal.keys("Escape")
    terminal.ready("Which lamp supplier", "d show details", loaded=lambda s: "── PREVIEW" not in s)
    terminal.keys("d")
    terminal.wait("── PREVIEW")
    terminal.resize(80, 24)
    terminal.keys("?")
    terminal.ready("Keys", hint="esc close", loaded=lambda s: "ori tui · :" in s)
    terminal.keys("End")
    terminal.wait_row("ctrl-c", "exit")
    terminal.keys("Escape")
    terminal.gone("esc close · ↑↓ scroll")


def check_pointer(terminal, fixture):
    terminal.launch(project=fixture["projects"]["BCN"])
    terminal.project_ready()
    terminal.keys("Home")
    def selected():
        return next((line for line in terminal.screen().splitlines() if re.search(r"(?:^|│) *▌", line)), None)

    root = fixture["ids"]["BCN"]["root"]
    previous = poll(lambda: line if (line := selected()) and root in line.split() else None, terminal.screen)
    terminal.wheel("Release the harbour beacon", down=True)
    poll(lambda: line if (line := selected()) and line != previous else None, terminal.screen)
    terminal.click("Release the harbour beacon")
    screen = terminal.wait_row("▌", root, "Release the harbour beacon", full_screen=True)
    assert "┌ TASK" not in screen, screen
    terminal.open_row("Release the harbour beacon")
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")
    terminal.keys("Escape")


def check_text_fields(terminal, root, fixture):
    terminal.launch(project=root)
    screen = terminal.project_ready(plain=True)
    assert "N new task" in screen.splitlines()[-1]
    terminal.keys("/")
    terminal.wait_row("Best match", "closed shown")
    terminal.type("?")
    screen = terminal.wait("/ ?▏")
    assert "? keys" not in screen.splitlines()[-1]
    terminal.keys("Tab")
    terminal.ready("Best match")
    terminal.keys("?")
    terminal.ready("Keys", hint="esc close", loaded=lambda s: "ori tui · :" in s)
    terminal.keys("Escape")
    terminal.ready("Best match")
    terminal.keys("Escape")
    terminal.project_ready()
    terminal.keys("N")
    terminal.wait("New task in")
    terminal.wait("‹ Task ›")
    terminal.keys("Tab")
    terminal.paste("Does it hold")
    terminal.type("?")
    screen = terminal.wait("Does it hold?")
    assert "? keys" not in screen.splitlines()[-1]
    terminal.keys("Escape")
    terminal.wait("Discard changes?")
    terminal.keys("Escape")
    terminal.wait("Does it hold?")
    terminal.keys("Escape")
    terminal.wait("Discard changes?")
    terminal.keys("Enter")
    terminal.project_ready()

def check_search_footer(screen, *, settings):
    footer = screen.splitlines()[-1]
    hints = re.split(r" · ", re.split(r" {2,}", footer.strip())[0])
    allowed = ("enter open", "↑↓ results", "tab filters", "ctrl-r reset", "esc close")
    if settings:
        allowed += ("←→ change", "? keys")
    assert all(hint in allowed for hint in hints), footer
    if "No matches for" in screen or "Searching…" in screen:
        assert "enter open" not in hints and "↑↓ results" not in hints, footer
    else:
        assert hints[0] == "enter open", footer
    assert ("? keys" in hints) == settings, footer


def check_search(terminal, fixture, admin):
    project = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]
    name = fixture["artifacts"]["project"]["name"]
    atl_milestone = fixture["ids"]["ATL"]["milestone"]
    ready_search(admin, fixture)
    for query, task, active_only in (
        ("Dredge.*approach", atl_milestone, True),
        ("Paint the lighthouse door", ids["closed"], False),
    ):
        def indexed():
            hits = admin.call("search_query", all=True, text=query, mode="regex",
                              verbose=True, active_only=active_only)["items"]
            return any(hit.get("task_id") == task for hit in hits)

        poll(indexed, lambda: f"Search index missing {task} for {query!r}")

    for theme in THEMES:
        for width, height in SIZES:
            terminal.resize(width, height)
            terminal.launch(project=project, theme=theme)
            terminal.project_ready()
            open_lantern_search(terminal, fixture)
            screen = terminal.ready("/ lantern▏", "enter open", plain=True)
            bounds=terminal.modal_bounds(screen,"Search")
            assert bounds,screen
            x,top,right,bottom=bounds
            rows = [match[1] for line in screen.splitlines()[top+1:bottom]
                    if (match := re.match(r"^\s*▌?\s*([A-Z]+-[A-Z]+-\d+) {2,}\S", line[x+1:right]))]
            assert len(rows) == len(set(rows)) and ids["milestone"] in rows, screen
            check_search_footer(screen, settings=False)
            check_capture(screen, fixture, width)

            terminal.click(ids["milestone"])
            terminal.wait_row("Work", "Decisions", "Files", "Timeline")
            terminal.keys("Escape")
            terminal.wait("/ lantern▏")
            terminal.wait_row("▌", ids["milestone"], "Commission the lantern")

            decision = ids["many_options"]
            terminal.click(decision)
            terminal.wait_row("Options", "25")
            terminal.keys("Escape")
            terminal.wait("/ lantern▏")
            terminal.wait_row("▌", decision, "Which berth gets the first lantern?")

            terminal.click(name)
            terminal.wait_row("Kind", "Stored file")
            terminal.keys("Escape")
            terminal.wait("/ lantern▏")
            terminal.wait_row("▌", name)

            terminal.keys("C-u")
            terminal.type("Dredge.*approach")
            terminal.wait("/ Dredge.*approach▏")
            terminal.keys("Tab")
            screen = terminal.wait_row("/ Dredge.*approach", footer="? keys", full_screen=True)
            check_search_footer(screen, settings=True)
            terminal.keys("Tab", "Right", "Right")
            poll(lambda: "In BCN · Pattern" in (screen := terminal.screen()) and "No matches for" in screen,
                 terminal.screen)
            terminal.keys("BTab", "Right")
            terminal.wait_row("All projects", "Pattern")
            screen = terminal.wait_row(atl_milestone, "Dredge the approach", footer="? keys", full_screen=True)
            check_search_footer(screen, settings=True)

            terminal.keys("Tab", "Left")
            terminal.wait_row("All projects", "Exact")
            screen = terminal.wait_row("No matches for", footer="? keys", full_screen=True)
            check_search_footer(screen, settings=True)

            terminal.keys("Right")
            terminal.wait_row(atl_milestone, "Dredge the approach")
            terminal.keys("BTab", "BTab", "C-u")
            terminal.type("Paint the lighthouse door")
            terminal.wait("/ Paint the lighthouse door▏")
            terminal.wait_row(ids["closed"], "Paint the lighthouse door")
            terminal.keys("Tab","Tab","Tab","Left")
            terminal.wait_row("Pattern", "closed hidden")
            terminal.wait("No matches for")
            terminal.keys("Right", "Right")
            terminal.wait_row("Pattern", "archived shown")
            screen = terminal.wait_row(ids["closed"], "Paint the lighthouse door", footer="? keys", full_screen=True)
            check_search_footer(screen, settings=True)
            terminal.finish()


def check_search_targets(terminal, fixture, admin):
    project = fixture["projects"]["BCN"]
    root = fixture["ids"]["BCN"]["root"]
    owner = dict(project=project, task=root, author=OWNER)
    admin.call("task_log", text="Starlitopal", **owner)
    admin.call("artifact_add", name="opal.txt", filename="opal.txt",
               bytes_base64=base64.b64encode(b"Sparklingopal").decode(), **owner)
    raw = "## **Résumé** and `Lighthouseaudit`"
    admin.call("task_note", text=raw, **owner)
    terminal.resize(120, 36)
    terminal.launch(project=project)
    terminal.project_ready()
    terminal.keys("/")
    terminal.wait("Best match")

    def search(text):
        poll(lambda: admin.call("search_query", project=project, text=text, mode="ranked",
                                verbose=True, active_only=True)["items"],
             lambda: f"Not indexed: {text}")
        terminal.keys("C-u")
        terminal.type(text)
        terminal.wait("/ " + text + "▏")
        terminal.wait_row("▌", root, footer="enter open")

    search("Starlitopal")
    terminal.wait_row("log", "Starlitopal")
    terminal.keys("Enter")
    terminal.wait_row("Starlitopal", footer="append log")
    terminal.keys("Escape")
    terminal.wait("/ Starlitopal▏")
    terminal.wait_row("▌", root)
    search("Sparklingopal")
    terminal.wait_row("▌", root, "opal.txt", "Sparklingopal")
    terminal.keys("Enter")
    terminal.wait_row("Owner", root)
    terminal.wait_row("Kind", "Stored file")
    terminal.keys("Escape")
    terminal.wait("/ Sparklingopal▏")
    terminal.wait_row("▌", root, "opal.txt")
    search("Lighthouseaudit")
    terminal.wait_row("note", "Résumé and Lighthouseaudit")
    terminal.keys("Tab", "Tab", "Right")
    terminal.wait("Exact")
    terminal.wait_row("note", raw)
    terminal.keys("Right")
    terminal.wait("Pattern")
    terminal.wait_row("note", raw)
    terminal.keys("Tab", "Tab", "Tab", "Left", "Space")
    terminal.wait("Status: Closed")
    terminal.wait("closed shown")
    terminal.keys("BTab", "BTab", "Left")
    terminal.wait("closed hidden")
    terminal.wait("Status: Any")
    terminal.wait_row("note", raw)
    terminal.keys("Tab", "Tab", "Left", "C-r")
    terminal.wait_row("Pattern", "closed shown")
    terminal.wait("Status: Any")
    terminal.wait("/ Lighthouseaudit▏")
    terminal.wait_row("note", raw)


def check_search_settings(terminal, fixture, cli, directory, server, stack):
    project = fixture["projects"]["BCN"]
    terminal.resize(120, 40)
    terminal.launch(project=project)
    terminal.project_ready()
    terminal.keys("/")
    terminal.wait_row("Best match", "closed shown")
    terminal.keys("Tab", "Tab", "Left")
    terminal.wait_row("Similar meaning", "closed shown")
    server.close()
    terminal.wait("Ori daemon is not reachable.")
    disabled = stack.enter_context(ExitStack())
    restart_same_port(cli[0], cli[2], directory / "registry", disabled, vectors=False)
    settings = client(f"http://127.0.0.1:{cli[2]}", StatusServiceClient).settings_json(Settings())
    assert settings.semanticSearch is False
    terminal.wait(settings.semanticFix)
    terminal.keys("Right")
    terminal.wait_row("Best match", "closed shown")
    terminal.gone(settings.semanticFix)
    terminal.keys("Left")
    terminal.wait_row("Similar meaning", "closed shown")
    terminal.wait(settings.semanticFix)
    disabled.close()
    terminal.wait("Ori daemon is not reachable.")
    enabled = stack.enter_context(ExitStack())
    restart_same_port(cli[0], cli[2], directory / "registry", enabled)

    def reconnected():
        screen = terminal.screen()
        return ("Ori daemon is not reachable." not in screen and settings.semanticFix not in screen
                and any("Similar meaning" in line and "closed shown" in line for line in screen.splitlines()))

    poll(reconnected, terminal.screen)
    return enabled


def check_task_refresh(terminal, fixture, admin):
    root = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]
    terminal.resize(120, 40)
    terminal.launch()
    terminal.open_row("Lantern rotation drifts")
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")
    admin.call("task_update", project=root, task=ids["defect"], title="Rotation diagnosis revised", author=OWNER)
    decision = admin.add(root, "decision", "Confirm spare lamp shipment?", OWNER,
                         parent=ids["root"], options=["Ship", "Hold"])
    updated = terminal.wait("Rotation diagnosis revised")
    assert ids["defect"] in updated, updated
    terminal.keys("Escape")
    open_decisions = admin.call("project_status", all=True)["counts"]["open_decisions"]
    assert open_decisions == 16, open_decisions
    terminal.wait_row("Open decisions", str(open_decisions))
    terminal.wait_row("▌", ids["defect"], "Rotation diagnosis revised")
    terminal.keys("Enter")
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")
    terminal.keys("a")
    terminal.wait("Edit fields")
    terminal.keys("x")
    terminal.wait("Only top-level tasks can be archived")
    admin.call("task_answer", project=root, task=decision, answer=1, author=OWNER)
    admin.call("task_update", project=root, task=ids["defect"], title="Lantern rotation drifts", author=OWNER)


def check_read_error(terminal, fixture):
    empty = Path(fixture["projects"]["HRB"])
    moved = empty.with_suffix(".moved")
    terminal.launch()
    terminal.ready("Which lamp supplier")
    empty.rename(moved)
    try:
        terminal.keys("r")
        screen = terminal.wait("could not be read:")
        assert "HRB" in screen and "os error" not in screen, screen
        assert "Check the project folder and restore access, or restore the .ori folder and its ledger from a consistent backup, then retry." in " ".join(
            line.split("│")[0].strip() for line in screen.splitlines()
        ), screen
    finally:
        moved.rename(empty)
    terminal.keys("r")
    terminal.wait("HRB is readable again.")
    terminal.gone("HRB is readable again.")


def check_register(terminal, directory, admin):
    terminal.launch(cwd=directory)
    terminal.ready("Which lamp supplier")
    terminal.keys("R")
    terminal.wait("Register project")
    terminal.keys("C-u")
    terminal.type("absent-project")
    terminal.keys("C-s")
    terminal.wait("Give the absolute path of an existing directory.")
    terminal.keys("Tab")
    terminal.wait("▌ ▏")
    terminal.keys("Tab")
    terminal.wait_row("i details", "? keys")
    terminal.keys("i")
    error = terminal.wait("invalid_argument")
    assert "absent-project" in error, error
    registered = directory / "registered"
    registered.mkdir()
    terminal.keys("Tab")
    terminal.keys("C-u")
    terminal.type(registered.name)
    terminal.keys("C-s")
    terminal.wait("Registered")
    assert str(registered) in admin.call("project_list")["projects"]
    from_picker = directory / "from-picker"
    from_picker.mkdir()
    terminal.launch(cwd=directory)
    terminal.ready("Which lamp supplier")
    terminal.keys("P")
    terminal.keys(*PICKER_LAST_ROW_KEYS)
    terminal.wait_row("Register project…")
    terminal.keys("Enter")
    terminal.wait("ctrl-s register")
    terminal.keys("C-u")
    terminal.type(from_picker.name)
    terminal.keys("C-s")
    terminal.wait("Registered")
    assert str(from_picker) in admin.call("project_list")["projects"]
    terminal.wait_row("[from-picker]")
    terminal.keys("P")
    terminal.wait_row("from-picker")


def check_start_directory(terminal, fixture, directory):
    atl2 = Path(fixture["projects"]["ATL2"])
    nested = atl2 / "work" / "notes"
    nested.mkdir(parents=True)
    link = directory / "link-atl2"
    link.symlink_to(atl2)
    orphan = unregistered_ledger(directory)
    bcn = fixture["projects"]["BCN"]
    for width, height in ((80, 24), (120, 40)):
        terminal.resize(width, height)
        terminal.launch()
        terminal.ready("Which lamp supplier")
        terminal.keys("Tab", "Tab")
        tabbed = terminal.ready("1 Needs you", plain=True, loaded=lambda s: "[ATL2(" in s.splitlines()[0])
        for cwd in (nested, link):
            terminal.launch(cwd=cwd)
            screen = terminal.ready("1 Needs you", plain=True, loaded=lambda s: "[ATL2(" in s.splitlines()[0])
            first = screen.splitlines()[0]
            assert re.search(r"All Projects +\[ATL2\(1\)\]", first) and "[All Projects]" not in first, screen
            assert screen.splitlines()[-1] == tabbed.splitlines()[-1], (screen, tabbed)
        terminal.keys("Escape")
        screen = terminal.ready("1 Needs you", plain=True, loaded=lambda s: "[ATL2(" in s.splitlines()[0])
        assert f"[{badge_label(fixture, 'ATL2')}]" in screen.splitlines()[0], screen
        terminal.launch(cwd=atl2 / "work", project=bcn)
        screen = terminal.project_ready(plain=True)
        assert f"[{badge_label(fixture, 'BCN')}]" in screen.splitlines()[0], screen
        terminal.launch(project=atl2 / "work")
        screen = terminal.ready("Open  All  Archived", plain=True, loaded=lambda s: "[ATL2(" in s.splitlines()[0] and loaded_project(s))
        assert f"[{badge_label(fixture, 'ATL2')}]" in screen.splitlines()[0], screen
        terminal.launch(cwd=directory)
        screen = terminal.ready("Which lamp supplier", plain=True)
        assert "[All Projects]" in screen.splitlines()[0], screen
        terminal.launch(cwd=orphan / "inner" / "x")
        screen = terminal.ready("This folder is not registered. Press R to register it.", plain=True)
        terminal.keys("R")
        screen = terminal.wait("Register project")
        assert f"{orphan.name}▏" in screen and "/orphan/inner" not in screen, screen


def check_offline_start(terminal):
    with socket.socket() as unused:
        unused.bind(("127.0.0.1", 0))
        terminal.resize(120, 40)
        terminal.launch(port=unused.getsockname()[1])
        terminal.wait("No data loaded yet.")
        views = ("Needs you", "Open decisions", "Timeline", "All tasks", "All flows", "All projects")
        for key in (6, 1, 2, 3, 4, 5, 6):
            terminal.keys(str(key))
            heading = views[key - 1]
            screen = terminal.frame(lambda s: any(l.strip()==heading for l in s.splitlines()[3:]),heading)
            assert "Ori daemon is not reachable." in screen and "No data loaded yet." in screen, screen
            assert not any(text in screen for text in (
                "No projects", "Register a directory", "No open tasks", "Nothing needs you",
                "No decisions", "No events", "No flows", "No changes yet",
            )), screen
        terminal.finish()


def check_offline_retry(terminal):
    requests = SimpleQueue()

    class Unavailable(BaseHTTPRequestHandler):
        def do_GET(self):
            self.send_error(503)

        def do_POST(self):
            requests.put(self.path)
            self.send_error(503)

        def log_message(self, *_args):
            pass

    with ThreadingHTTPServer(("127.0.0.1", 0), Unavailable) as server:
        worker = Thread(target=server.serve_forever)
        worker.start()
        try:
            terminal.launch(port=server.server_port)
            terminal.wait("Ori daemon is not reachable.")
            assert requests.get(timeout=12) == "/api/ProjectService/projectStatus"
            assert requests.empty()
            terminal.keys("r")
            assert requests.get(timeout=12) == "/api/ProjectService/projectStatus"
        finally:
            server.shutdown()
            worker.join()


def check_reconnect(terminal, fixture, admin, cli, directory, server, stack):
    root = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]
    terminal.launch(project=root)
    terminal.project_ready()
    terminal.keys("N")
    terminal.wait("New task in")
    terminal.wait("‹ Task ›")
    terminal.keys("Tab")
    terminal.type("Draft survives reconnect")
    terminal.keys("Tab")
    terminal.type("Capture evidence after the daemon restarts.")
    terminal.wait("Capture evidence after the daemon restarts.")
    server.close()
    offline = terminal.wait("Showing data from")
    assert "Ori daemon is not reachable." in offline and "Draft survives reconnect" in offline, offline
    restart_same_port(cli[0], cli[2], directory / "registry", stack)
    admin.call("task_update", project=root, task=ids["root"], title="Beacon after reconnect", author=OWNER)
    online = terminal.gone("Ori daemon is not reachable.")
    assert "Draft survives reconnect" in online, online
    terminal.keys("C-s")
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")
    assert any(task["title"] == "Draft survives reconnect"
               for task in admin.call("task_list", project=root, root=True)["items"])
    terminal.keys("Escape")
    terminal.ready("Beacon after reconnect", loaded=loaded_project)


TASK_ROW = re.compile(r"^\s*▌?\s*[?■◐◇✓○✕●◌]?\s*([A-Z]+-[A-Z]+-\d+) +\S")
AGE = r"(?:\d+[smhd] ago|just now)"


def needs_rows(screen):
    rows = [line.split("│", 1)[0] for line in screen.splitlines()]
    return [(match[1], line) for line in rows if (match := TASK_ROW.match(line))]


def assert_no_question_writes(screen):
    assert not re.search(r"\bAsk\b|Edit question|\bReopen\b|Related actions", screen), screen


def check_needs(terminal, fixture, binary, directory, stack):
    ids = fixture["ids"]
    for width, height in SIZES:
        terminal.resize(width, height)
        terminal.launch()
        screen = terminal.ready("── DECISIONS ──", plain=True)
        rows = needs_rows(screen)
        decisions = [line for task, line in rows if "-Q-" in task]
        limit = 6 if height == 24 else 12
        assert len(decisions) == limit and f"{15 - limit} more in Decisions" in screen, screen
        assert "── BLOCKED ──" in screen and "── WAITING ON A REPLY ──" in screen, screen
        assert "◐ Waiting · await:" in screen, screen
        for row in decisions:
            project = row.split()[-1]
            assert project in fixture["projects"], (row,screen)
        headings=("── DECISIONS ──","── BLOCKED ──","── WAITING ON A REPLY ──","── IN PROGRESS ──")
        positions = [screen.index(h) for h in headings if h in screen]
        assert len(positions) >= 3 and positions == sorted(positions), (positions, screen)
        terminal.keys("Home")
        seen=set()
        previous=None
        for position in range(limit+8):
            selected=terminal.frame(lambda s:any("▌" in row.split("│")[0] and row!=previous for row in s.splitlines()),"Selection unavailable")
            row=next(row for row in selected.splitlines() if "▌" in row.split("│")[0])
            match=TASK_ROW.match(row)
            if match:
                identity=(match[1],row.split("│")[0].strip())
                assert identity not in seen,(identity,selected)
                seen.add(identity)
            if position<limit+7:
                previous=row
                terminal.keys("Down")
        assert len(seen)==limit+7,seen
        check_capture(screen, fixture, width)
        assert_no_question_writes(screen)

    terminal.resize(120, 40)
    terminal.launch()
    terminal.wait("Lantern rotation drifts")
    while ids["BCN"]["defect"] not in terminal.wait_row("▌").split("│")[0]:
        previous = terminal.wait_row("▌")
        terminal.keys("Down")
        poll(lambda: terminal.wait_row("▌") != previous, terminal.screen)
    terminal.wait("replacement motor")

    calm = start_daemon(stack, binary, directory / "calm-registry", os.environ)
    portal["Admin"](calm).call("project_add", project=fixture["projects"]["HRB"], key="HRB")
    terminal.launch(port=calm[2])
    terminal.ready("Nothing needs you right now")
    screen = terminal.wait("Agents ask here when they need you.")
    assert "No open decisions, no blocked tasks and no flows waiting on a reply." in screen
    assert re.search(r"\b1 Needs you +2 Decisions +3 Timeline\b", screen.splitlines()[1]), screen
    assert "4 all tasks" in screen.splitlines()[-1] and "? keys" in screen.splitlines()[-1], screen


def check_decisions(terminal, fixture, admin):
    root = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]
    terminal.resize(80, 24)

    def open_decisions():
        terminal.launch()
        terminal.ready("Which lamp supplier")
        terminal.keys("2")
        terminal.decisions_ready()

    open_decisions()
    terminal.open_row(ids["many_options"])
    for index in (1, 13, 25):
        if index == 13:
            terminal.keys(*(["Down"] * 12))
        if index == 25:
            terminal.keys("End")
        screen = terminal.wait_row("▌", f"Berth {index}", footer=f"option {index} of 25", full_screen=True)
        assert screen.count("▌") == 1, screen
        shown = [int(n) for n in re.findall(
            r"^ *▌? *\d+ +Berth (\d+)(?: +(?:Recommended|Chosen))? *$", screen, re.M)]
        assert shown and index in shown, screen
        assert any("↑ " in line for line in screen.splitlines()[1:-1]) == (shown[0] > 1), screen
        if shown[0] > 1:
            assert f"↑ {shown[0] - 1} more" in screen, screen
        if shown[-1] < 25:
            assert f"↓ {25 - shown[-1]} more options" in screen, screen
        else:
            assert "↓" not in "\n".join(screen.splitlines()[1:-1]), screen
        check_capture(screen, fixture, 80)
    terminal.keys("+")
    expected = ("The berth lights must stay visible in fog. " * 20)[:portal["CONTEXT_CHARACTERS"]].rstrip()
    poll(lambda: expected in " ".join(terminal.screen().split()), terminal.screen)
    terminal.keys("Escape")
    terminal.wait("option 25 of 25")

    terminal.keys("Enter")
    screen = terminal.ready("Record “Berth 25” for " + ids["many_options"] + "?", "enter record answer", plain=True)
    assert re.search(r"^ +─{4,} *\n +Record “Berth 25” for ", screen, re.M), screen
    assert "✓ selected" in screen and "Write a different answer" not in screen, screen
    footer = screen.splitlines()[-1].strip()
    assert footer == "enter record answer · esc back to options", footer
    assert admin.call("task_show", project=root, task=ids["many_options"])["resolution"] == "open"
    terminal.type("All-weather access")
    terminal.keys("Escape")
    terminal.wait("Discard changes?")
    terminal.keys("Escape")
    def kept_reason():
        screen = terminal.screen()
        if "Discard changes?" not in screen and "All-weather access" in screen:
            return screen
    poll(kept_reason, terminal.screen)
    terminal.keys("Enter")
    terminal.wait(f"✓ Recorded “Berth 25” for {ids['many_options']}.")
    recorded = admin.call("task_show", project=root, task=ids["many_options"])
    assert (recorded["answer"], recorded["reason"], recorded["answerer"]["kind"]) == (
        "Berth 25", "All-weather access", "owner")
    terminal.keys("v")
    terminal.ready("newest answer first", loaded=lambda s: "▌" in s)
    terminal.open_row(ids["many_options"])
    answered = terminal.wait_row("Answer  ", "option 25 of 25", full_screen=True)
    assert "“All-weather access”" in answered, answered
    terminal.keys("h")
    history = terminal.frame(lambda s: "  asked" in s and "  answered  Berth 25" in s and "▌" in s,
                             "Missing decision history")
    assert any(line.strip().startswith(f"History · {ids['many_options']}") and TIMELINE_ZONE in line for line in history.splitlines()), history
    assert history.count(ids["many_options"]) == 1, history
    terminal.keys("Escape")
    terminal.wait_row("Answer  ", "option 25 of 25")

    open_decisions()
    terminal.open_row(ids["duplicate_labels"])
    terminal.wait("Options  3")
    terminal.keys("End")
    terminal.wait("option 3 of 3")
    terminal.keys("Enter")
    terminal.wait("Record “Revised report”")
    terminal.keys("Enter")
    terminal.wait("✓ Recorded “Revised report”")
    assert admin.call("task_show", project=root, task=ids["duplicate_labels"])["chosen_option"] == 3

    open_decisions()
    terminal.open_row(ids["written_open"])
    screen = terminal.ready("Written answer", "ctrl-s record answer", plain=True)
    footer = screen.splitlines()[-1].strip()
    assert footer == "ctrl-s record answer · enter new line · tab reason · esc back", footer
    terminal.type("Green")
    terminal.keys("Enter")
    terminal.type("Flashing every four seconds")
    terminal.keys("Tab")
    terminal.type("Visible in fog")
    terminal.keys("Enter")
    terminal.ready("Visible in fog", "ctrl-s record answer")
    terminal.keys("C-s")
    terminal.wait("✓ Recorded")
    answer = admin.call("task_show", project=root, task=ids["written_open"])
    assert (answer["answer"], answer["reason"]) == ("Green\nFlashing every four seconds", "Visible in fog")
    terminal.keys("v")
    terminal.ready("newest answer first", loaded=lambda s: "▌" in s)
    terminal.open_row(ids["written_open"])
    written = terminal.ready("“Visible in fog”", plain=True, loaded=lambda s: "asked by" in s)
    assert "written answer" in written, written

    open_decisions()
    decision = ids["decisions"][0]
    terminal.open_row(decision)
    terminal.wait("Options  2")
    terminal.keys("Down")
    terminal.wait("option 2 of 2")
    terminal.keys("Enter")
    terminal.wait("Record “Harbourlamp”")
    admin.call("task_answer", project=root, task=decision, answer=1,
               reason="Supplier confirmed.", author=portal["agent"](0))
    terminal.keys("Enter")
    screen = terminal.wait("Your answer was not recorded.")
    conflict = " ".join(screen.split())
    assert "harbour-reviewer answered this decision" in conflict and "Your choice: “Harbourlamp”" in conflict
    assert any("Answer" in row and "option 1 of 2" in row and "Northlight" in row
               for row in screen.splitlines()), screen
    assert "“Supplier confirmed.”" in screen, screen
    assert_no_question_writes(screen)
    terminal.keys("?")
    terminal.ready("Keys", "esc close")
    terminal.keys("End")
    assert_no_question_writes(terminal.wait("Forms and confirm"))


def check_task_history(terminal, fixture):
    root = fixture["projects"]["BCN"]
    terminal.resize(120, 40)
    terminal.launch(project=root)
    terminal.open_row("Import the harbour specification")
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")
    for _ in range(MAX_HISTORY_PAGES):
        terminal.keys("End")
        row = poll(
            lambda: next((line for line in terminal.screen().splitlines()
                          if "▌" in line and ("Older history" in line or IMPORTED_HISTORY in line)), None),
            terminal.screen,
        )
        if IMPORTED_HISTORY in row:
            break
        terminal.keys("Enter")
        terminal.frame(lambda s: any("▌" in line and "Older history" not in line for line in s.splitlines()),
                       "History did not advance")
    else:
        raise AssertionError(f"Missing {IMPORTED_HISTORY!r} after {MAX_HISTORY_PAGES} pages")
    terminal.keys("Escape")
    terminal.ready("Import the harbour specification", loaded=loaded_project)


def check_timeline(terminal, fixture, admin):
    root = fixture["projects"]["BCN"]
    spec = fixture["ids"]["BCN"]["spec"]
    for width, height in SIZES:
        terminal.resize(width, height)
        terminal.launch()
        terminal.ready("Which lamp supplier")
        terminal.keys("3")
        screen = terminal.ready(TIMELINE_ZONE, plain=True, loaded=lambda s: "▌" in s)
        assert "enter open task" in screen.splitlines()[-1], screen
        assert "logs off" not in screen.splitlines()[1] and "logged progress on" not in screen, screen
        assert screen.count("▌") == 1, screen
        check_capture(screen, fixture, width)
        terminal.keys("P")
        picker = terminal.frame(project_picker, "Missing focused project")
        assert picker.count("▌") == 1, picker
        terminal.keys("Escape")
        terminal.ready(TIMELINE_ZONE, loaded=lambda s: any("▌" in line.split("│")[0] for line in s.splitlines()))
        terminal.keys("F")
        editor = terminal.ready("Filters", TIMELINE_FILTER_HINT, plain=True)
        assert "Task ID" not in editor and "[x] Status" in editor, editor
        assert "Period from (Europe/Kyiv)" in editor and "Period to (Europe/Kyiv" in editor, editor
        check_capture(editor, fixture, width)
        terminal.keys("Escape")

    terminal.resize(120, 40)
    terminal.launch(project=root)
    terminal.project_ready()
    terminal.keys("2")
    terminal.decisions_ready()
    terminal.keys("v")
    terminal.ready("newest answer first", "tab next project")
    terminal.keys("v")
    terminal.ready("Open  Answered  All", loaded=lambda s: "newest answer first" not in s and "oldest first" not in s)
    terminal.keys("3")
    terminal.ready(TIMELINE_ZONE, loaded=lambda s: "▌" in s)

    def open_filter():
        terminal.keys("F")
        editor = terminal.ready("Filters", TIMELINE_FILTER_HINT, plain=True)
        check_capture(editor, fixture, 120)

    events = {event["event_id"]: event for event in admin.events(project=root, task=spec)}
    latest_note = next(event for event in events.values()
                       if event["type"] == "note" and event["text"].startswith("Survey note "))
    undated = events[fixture["ids"]["BCN"]["undated_log"]]
    open_filter()
    def focused_choice(label, value):
        def matches(screen):
            lines = screen.splitlines()
            mark = "x" if value == "On" else " "
            return any(f"▌[{mark}] {label}" in line for line in lines)
        terminal.frame(matches, f"Missing focused {label} choice")

    terminal.keys("Space", "Tab")
    focused_choice("Notes", "On")
    terminal.keys("Tab", "Tab", "Space", "Tab", "Space", "Tab", "Space", "Tab", "Space", "Tab")
    terminal.type(spec)
    terminal.keys("C-s")
    terminal.ready(TIMELINE_ZONE)
    first_note = next(event for event in events.values() if event["type"] == "note")
    assert first_note["text"].startswith("Long survey note.")

    def selected_note(note):
        terminal.keys("i")
        screen = terminal.wait(note["event_id"])
        lines = screen.splitlines()
        marker = next(i for i, line in enumerate(lines) if "▌" in line.split("│")[0])
        assert note["text"] in lines[marker + 1], screen
        return screen

    terminal.keys("i")
    terminal.wait("Long survey note.")
    terminal.keys("i")
    terminal.gone(first_note["event_id"])
    terminal.keys("Down")
    before = terminal.wait_row("▌", spec, full_screen=True)
    check_capture(before, fixture, 120)
    revision = f"r{latest_note['revision']}"
    assert f" · {revision}" not in before, before
    after = selected_note(latest_note)
    assert f"Event {latest_note['event_id']} · {revision}" in after, after
    details = " ".join(line.split("│")[0].strip() for line in after.splitlines())
    recorded = re.search(r"Recorded .*? · (\S+Z) · session (\S+)", details)
    assert recorded and recorded[2] == latest_note["author"]["session"], after
    assert recorded[1] == latest_note["recorded_at"], after
    check_capture(after, fixture, 120, technical=True)
    terminal.keys("i")
    terminal.gone(latest_note["event_id"])
    terminal.keys("Enter")
    terminal.ready("Branch activity · logs hidden", loaded=lambda s: "Work" in s and "▌" in s)
    terminal.keys("Escape")
    terminal.ready(TIMELINE_ZONE, loaded=lambda s: "▌" in s)

    notes = [event for event in events.values() if event["type"] == "note"]
    last_on_first_page, next_note = notes[24:26]

    terminal.keys("End")
    selected_note(last_on_first_page)
    terminal.keys("i")
    terminal.gone(last_on_first_page["event_id"])
    terminal.keys("]")
    poll(lambda: re.search(r"↓ \d+ more events", terminal.screen()), terminal.screen)
    terminal.keys("Down")
    selected_note(next_note)
    terminal.keys("i")
    terminal.gone(next_note["event_id"])

    open_filter()
    terminal.keys("Tab")
    focused_choice("Notes", "On")
    terminal.keys("Tab")
    focused_choice("Logs", "Off")
    terminal.keys("Space", "C-s")
    terminal.ready("logs on")
    for _ in range(MAX_HISTORY_PAGES):
        terminal.keys("End")
        screen = terminal.wait_row("▌", spec, full_screen=True)
        terminal.keys("i")
        screen = terminal.frame(lambda s: s if "Event " in s and "Recorded " in s else None,
                                "Missing selected event detail")
        if undated["event_id"] in screen:
            break
        terminal.keys("i")
        assert LOAD_OLDER in screen, screen
        terminal.keys("]")
        poll(lambda: re.search(r"↓ \d+ more events", terminal.screen()), terminal.screen)
    else:
        raise AssertionError(screen)
    assert LOAD_OLDER not in screen, screen
    check_capture(screen, fixture, 120, technical=True)

    today = datetime.now(KYIV).date()

    def event_row(event, screen):
        lines = screen.splitlines()
        line = next(i for i, line in enumerate(lines) if "▌" in line.split("│")[0])
        row = lines[line].split("│", 1)[0].lstrip(" ▌")
        assert event["text"] in lines[line + 1] and event["event_id"] in screen, screen
        header = next(text for line in reversed(lines[:line])
                      if re.fullmatch(r"Today|Yesterday|Undated|[A-Z][a-z]+ \d+ [A-Z][a-z]+",
                                      text := line.split("│", 1)[0].strip()))
        return row, header

    row, header = event_row(undated, screen)
    recorded_date = undated.get("recorded_date")
    expected_day = day_heading(datetime.fromisoformat(recorded_date).date(), today) if recorded_date else "Undated"
    assert row.startswith("—") and header == expected_day, f"Undated import without a date:\n{screen}"

    crosses_midnight = False
    chronological = all_items(admin, "timeline", project=root, task=spec, event=["note", "log"])
    dated = [event for event in chronological if event["event_id"] in fixture["dates"]["events"]]
    assert len(dated) == len(fixture["dates"]["events"])
    for event in reversed(dated):
        terminal.keys("Up")
        terminal.wait_row("▌", spec, full_screen=True)
        terminal.keys("i")
        screen = terminal.wait(event["event_id"])
        utc = datetime.fromisoformat(fixture["dates"]["events"][event["event_id"]]).astimezone(timezone.utc)
        local = utc.astimezone(KYIV)
        row, header = event_row(event, screen)
        assert row.startswith(local.strftime("%H:%M") + " ") and header == day_heading(local.date(), today), screen
        if utc.date() != local.date():
            crosses_midnight = True
            assert header != day_heading(utc.date(), today), screen
    if not crosses_midnight:
        print("Timeline UTC-date exclusion not applicable: fixture instants stay on the same date in Europe/Kyiv.")

    terminal.keys("x")
    terminal.ready(TIMELINE_ZONE)


def check_decisions_and_history(terminal, fixture, admin):
    root = fixture["projects"]["BCN"]
    decision = fixture["ids"]["BCN"]["decisions"][1]
    terminal.resize(120, 40)
    terminal.launch()
    terminal.ready("Which lamp supplier")
    terminal.keys("2")
    terminal.decisions_ready()
    terminal.open_row(decision, task_row=True)
    terminal.ready("Options  2")
    confirmation = f"Record “Northlight” for {decision}?"
    terminal.click("Northlight")
    terminal.ready(confirmation, "enter record answer")
    terminal.keys("Escape")
    terminal.wait_row("▌", "Northlight", footer="option 1 of 2")
    assert admin.call("task_show", project=root, task=decision)["resolution"] == "open"
    terminal.keys("Right")
    terminal.ready(confirmation, "enter record answer")
    terminal.keys("Right")
    terminal.ready(confirmation, "enter record answer")
    assert admin.call("task_show", project=root, task=decision)["resolution"] == "open"
    terminal.keys("Escape")
    terminal.wait_row("▌", "Northlight", footer="option 1 of 2")
    terminal.keys("Left")
    terminal.decisions_ready()
    terminal.open_row(decision, task_row=True)
    terminal.ready("Options  2")
    terminal.click("Northlight")
    terminal.ready(confirmation, "enter record answer")
    terminal.keys("Enter")
    terminal.wait(f"✓ Recorded “Northlight” for {decision}.")
    terminal.keys("v")
    terminal.ready("newest answer first", loaded=lambda s: "▌" in s)
    terminal.open_row(decision, task_row=True)
    terminal.wait_row("Answer", "Northlight", "by You")
    assert admin.call("task_show", project=root, task=decision)["answer"] == "Northlight"
    check_task_history(terminal, fixture)


def check_x_archives_selected_row(terminal, heading):
    def normalized_screen(screen):
        return "\n".join(line.rstrip() for line in screen.splitlines()).rstrip("\n")

    before = normalized_screen(terminal.screen())
    terminal.keys("x")
    terminal.wait("Archive ")
    terminal.keys("Escape")
    screen = terminal.ready(heading, plain=True, loaded=lambda s: "esc cancel" not in s.splitlines()[-1])
    after = normalized_screen(screen)
    assert after == before, (before, after)
    return screen


def check_project_and_workspace_pages(terminal, fixture, admin):
    project = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]

    def select(task):
        def selected():
            return next((line for line in terminal.screen().splitlines()
                         if re.search(r"(?:^|│) *▌", line)), "")

        current = poll(selected, terminal.screen)
        if ids["root"] not in current:
            terminal.keys("Home")
            current = poll(lambda: row if ids["root"] in (row := selected()) else None, terminal.screen)
        for _ in range(80):
            if re.search(rf"\b{re.escape(task)}\b", current):
                return
            terminal.keys("Down")
            current = poll(lambda: row if (row := selected()) and row != current else None, terminal.screen)
        raise AssertionError(terminal.screen())

    for width, height in SIZES:
        terminal.resize(width, height)
        terminal.launch(project=project)
        terminal.project_ready()
        select(ids["root"])
        screen = terminal.wait("Verify the light sequence.")
        assert "PREVIEW ·" in screen, screen
        select(ids["defect"])
        terminal.wait("replacement motor")
        if width >= 110:
            assert "Flows waiting" in terminal.wait("BCN STATUS")
        terminal.filter_tasks("lantern")
        filtered = terminal.ready("ancestors dimmed", plain=True)
        assert re.search(r"\d+ match, ancestors dimmed", filtered) and "Release the harbour beacon" in filtered
        terminal.keys("x")
        terminal.gone("ancestors dimmed")
        terminal.filter_tasks("zzzzzzzzzzzz")
        assert "No tasks match this filter." in terminal.wait("No tasks match this filter.")
        terminal.keys("x")
        terminal.project_ready()
        check_capture(check_x_archives_selected_row(terminal, "Release the harbour beacon"), fixture, width)

    terminal.resize(160, 48)
    select(ids["blocks_many"])
    blocks = re.compile(
        rf"\b{re.escape(ids['blocks_many'])}\b[^\n]*"
        r"Blocks BCN-T-10, BCN-T-11, BCN-T-12 \+2\b"
    )
    poll(lambda: blocks.search(terminal.screen()), terminal.screen)
    terminal.keys("2")
    terminal.decisions_ready()
    terminal.keys("v")
    terminal.ready("newest answer first", "tab next project")
    terminal.keys("v")
    terminal.ready("Open  Answered  All", loaded=lambda s: "newest answer first" not in s and "oldest first" not in s)
    terminal.keys("3")
    terminal.ready(TIMELINE_ZONE, loaded=lambda s: "▌" in s)
    terminal.keys("6")
    terminal.ready("Light characteristic chart")
    terminal.keys("3")
    terminal.ready(TIMELINE_ZONE, loaded=lambda s: "▌" in s)
    terminal.keys("2")
    terminal.ready("Open  Answered  All", loaded=lambda s: "newest answer first" not in s and "oldest first" not in s)
    terminal.keys("V")
    terminal.ready("newest answer first")
    terminal.keys("V")
    terminal.decisions_ready()
    terminal.keys("4")
    terminal.ready(ids["blocks_many"], loaded=lambda s: loaded_project(s) and any(
        "▌" in line and ids["blocks_many"] in line for line in s.splitlines()))
    terminal.keys("6")
    terminal.ready("Light characteristic chart")
    terminal.wait_row("beacon-report.txt", "stored", "25 B")
    terminal.keys("End", "Up")
    terminal.wait_row("▌", "beacon-report.txt")
    terminal.wait_row("task", ids["root"])
    terminal.keys("Home")
    terminal.wait_row("▌", fixture["artifacts"]["project"]["name"], footer="s save a copy")
    terminal.keys("s")
    terminal.wait("Save to local path")
    terminal.keys("Escape")
    terminal.gone("Save to local path")
    terminal.open_row("Light characteristic chart")
    details = "Location    https://example.test/charts/beacon"
    terminal.ready(details)
    terminal.keys("Escape")
    terminal.ready("Light characteristic chart", loaded=lambda s: details not in s)

    terminal.resize(120,40)
    terminal.keys("p","4")
    first = terminal.ready("4 All tasks", " shown", plain=True,
                           loaded=lambda s: "Open  All  Archived" in s.splitlines()[1] and "▌" in s)
    selected = next(line for line in first.splitlines() if "▌" in line)
    terminal.keys("End")
    end_screen = terminal.frame(
        lambda s: any("▌" in line and line != selected for line in s.splitlines()),
        "End did not move the selection",
    )
    list_rows = [line.split("│")[0] for line in end_screen.splitlines()]
    duplicates = [line for line in list_rows if "ATL-T-1" in line]
    assert len(duplicates) == 2, end_screen
    assert any("Chart the approach channel" in line for line in duplicates), end_screen
    assert any("Rebuild the outer breakwater" in line for line in duplicates), end_screen
    terminal.keys("Home")
    terminal.wait_row(selected.strip())
    terminal.keys("f")
    terminal.wait("apply filters")
    terminal.keys("Tab", "Tab", "Right", "Right", "Right", "Tab", "Right", "Right", "Right", "C-s")
    terminal.ready("Defect, Blocked", "ancestors dimmed")
    terminal.keys("x")
    terminal.ready("4 All tasks", " shown · open")
    terminal.keys("End")
    terminal.wait_row("ATL-T-1", "Chart the approach channel", footer=" shown")
    terminal.keys("Home")
    terminal.wait_row(selected.strip())
    check_capture(check_x_archives_selected_row(terminal, "Open  All  Archived"), fixture, 120)

    terminal.keys("5")
    screen = terminal.wait_row("Active", "Waiting", "Running", footer="shown, all loaded", full_screen=True)
    assert "4/8r" in screen, screen
    flow_data = all_items(admin, "flow_list", all=True)
    states = ("waiting", "running", "paused", "closed")
    counts = {state: sum(row["state"] == state for row in flow_data) for state in states}
    header = screen.splitlines()[1]
    assert f"All {len(flow_data)}" in header, header
    for state, count in counts.items():
        assert f"{state.title()} {count}" in header, header
    badges = ("◐ Waiting", "● Running", "◇ Paused", "✓ Closed")
    for state, badge in zip(states, badges, strict=True):
        terminal.keys("v")
        screen = terminal.wait_row("▌", badge, footer=f"{counts[state]} shown, all loaded", full_screen=True)
    terminal.keys("v")
    screen = terminal.wait_row("▌", badges[0], footer=f"{len(flow_data)} shown, all loaded", full_screen=True)
    assert [screen.index(label) for label in badges] == sorted(
        screen.index(label) for label in badges
    ), screen
    assert ids["closed_flow"] in screen and ids["paused"] in screen
    check_capture(screen, fixture, 120)

    terminal.keys("6")
    screen = terminal.wait_row("With open work", "All registered", full_screen=True)
    assert "With open work" in screen and "HRB" in screen, screen
    terminal.keys("v")
    terminal.ready("With open work", loaded=lambda s:"HRB" not in "".join(s.splitlines()[3:]))
    terminal.launch(project=fixture["projects"]["HRB"])
    screen = terminal.wait("No tasks yet")
    assert "N creates the first task. Agents add work over MCP." in screen
    assert "Import an earlier ledger with ori project import SNAPSHOT" in screen
    check_capture(screen, fixture, 120)


def check_restoration(terminal):
    for termination in ("q", signal.SIGINT, signal.SIGTERM):
        terminal.launch()
        terminal.ready("Which lamp supplier")
        assert terminal.tm("display-message", "-p", "#{alternate_on}").strip() == "1"
        if termination == "q":
            terminal.keys("q")
        else:
            shell = int(terminal.tm("display-message", "-p", "#{pane_pid}"))
            def child():
                processes = subprocess.check_output(["ps", "-axo", "pid=,ppid=,comm="], text=True)
                for line in processes.splitlines():
                    pid, parent, executable = line.split(maxsplit=2)
                    if int(parent) == shell and Path(executable).name == Path(terminal.binary).name:
                        return int(pid)
                return None
            os.kill(poll(child, terminal.screen), termination)
        poll(lambda: "Terminal restored" in terminal.raw_screen(), terminal.raw_screen)
        assert terminal.tm("display-message", "-p", "#{alternate_on} #{mouse_sgr_flag}").strip() == "0 0"
        terminal.launched = False


def check_scopes_and_row_actions(terminal, fixture, admin):
    project = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]
    check_scope_navigation(terminal, admin, project, ids, fixture)
    check_row_shortcuts_and_note(terminal, admin, project, ids["root"])
    check_search_filters(terminal, ids["root"])
    check_reopen_and_create(terminal, admin, project)


def check_scope_navigation(terminal, admin, project, ids, fixture):
    question = ids["decisions"][0]
    terminal.resize(120, 36)
    terminal.launch()
    terminal.wait("[All Projects]")
    bcn_badge = badge_label(fixture, "BCN")
    terminal.click(bcn_badge)
    screen = terminal.wait_row(f"[{bcn_badge}]", full_screen=True)
    assert f"1 Needs you {fixture['attention']['BCN']}" in screen, screen
    terminal.wait_row("Open decisions", "11")
    terminal.keys("w")
    terminal.wait("Written answer")
    terminal.keys("Escape")
    terminal.wait(f"[{bcn_badge}]")
    assert admin.call("task_show", project=project, task=question)["resolution"] == "open"
    terminal.keys("6")
    terminal.wait("Light characteristic chart")
    terminal.keys("Tab")
    terminal.ready("6 Files", loaded=lambda s: "[HRB" in s.splitlines()[0])
    terminal.keys("Tab")
    terminal.ready("All registered", loaded=lambda s: "[All Projects]" in s.splitlines()[0])
    terminal.keys(": ")
    terminal.wait("Commands")
    terminal.type("Timeline")
    terminal.wait_row("▌", "Timeline")
    terminal.keys("Enter")
    terminal.wait(TIMELINE_ZONE)
    terminal.keys("f")
    terminal.wait("logs on")
    terminal.keys("f")
    terminal.gone("logs on")
    terminal.keys("C-k")
    terminal.wait("Commands")
    terminal.type(project)
    terminal.wait_row("▌", "BCN ·")
    terminal.keys("Enter")
    screen = terminal.project_ready(plain=True)
    assert "[BCN(" in screen.splitlines()[0], screen
    terminal.keys(": ")
    terminal.wait("Commands")
    terminal.type(question)
    terminal.wait_row("▌", question)
    terminal.keys("Enter")
    terminal.wait("Options  2")
    terminal.keys("Escape")
    terminal.project_ready()
    terminal.keys("C-k")
    terminal.wait("Commands")
    terminal.type(ids["blocks_many"])
    terminal.wait_row("▌", ids["blocks_many"])
    terminal.keys("Enter")
    terminal.wait_row("Work", "Decisions")
    terminal.keys("Escape")
    terminal.project_ready()


def check_row_shortcuts_and_note(terminal, admin, project, root):
    for shortcut, heading in [("s", "Change status of "), ("e", "Edit "), ("L", "Append log entry")]:
        terminal.keys(shortcut)
        screen = terminal.wait(heading + (root if shortcut != "L" else ""))
        if shortcut == "s":
            assert "Reason" in screen and "Closed as" not in screen, screen
        terminal.keys("Escape")
        terminal.project_ready()
    terminal.keys("a", "c")
    terminal.wait("Add note to " + root)
    note = "Confirm the berth."
    terminal.type(note)
    assert not any(n["text"] == note for n in admin.call("task_show", project=project, task=root)["notes"])
    terminal.keys("C-s")
    terminal.wait("Note added.")
    assert admin.call("task_show", project=project, task=root)["notes"][-1]["text"] == note
    terminal.project_ready()


def check_search_filters(terminal, root):
    terminal.keys("/")
    terminal.wait("Type: Any")
    terminal.type("Release")
    terminal.keys("Tab", "Tab", "Right", "Tab", "Right")
    terminal.wait("In BCN · Exact text · archived shown")
    terminal.click("Type: Any")
    terminal.keys("Tab", "Right", "Space", "Space", "Tab", "Space", "Space")
    terminal.wait_row("Type: Task", "Status: In progress", "Field: Titles")
    terminal.wait_row("▌", root, "Release")
    terminal.keys("Right", "Space", "Tab")
    terminal.wait_row("Type: Task", "Status: In progress", "Field: Titles, Descriptions")
    terminal.keys("BTab", "x", "Tab")
    terminal.wait_row("Status: In progress", "Field: Any")
    terminal.keys("C-r")
    terminal.wait_row("Type: Any", "Status: Any", "Field: Any")
    terminal.wait("/ Release▏")
    terminal.wait("In BCN · Exact text · closed shown")
    terminal.keys("Escape")
    terminal.project_ready()


def check_reopen_and_create(terminal, admin, project):
    terminal.keys("2", "v")
    terminal.wait("newest answer first")
    row = terminal.wait_row("▌", "✓")
    answered = re.search(r"BCN-Q-\d+", row).group(0)
    terminal.keys("R")
    terminal.wait("Reopen " + answered)
    assert admin.call("task_show", project=project, task=answered)["resolution"] == "answered"
    terminal.keys("C-s")
    terminal.wait("Decision reopened.")
    assert admin.call("task_show", project=project, task=answered)["resolution"] == "open"
    terminal.keys("p", "N")
    terminal.wait("Top-level task")
    terminal.keys("Right", "Right")
    terminal.wait_row("▌", "/BCN ›")
    terminal.keys("Tab", "Tab")
    terminal.type("Record the beacon")
    terminal.keys("Tab")
    terminal.type("Inspect all lenses")
    terminal.keys("C-s")
    created = terminal.wait("Created BCN-T-")
    new_id = re.search(r"Created (BCN-T-\d+)", created).group(1)
    assert admin.call("task_show", project=project, task=new_id)["title"] == "Record the beacon"


def check_rejected_timeline(terminal, fixture, admin):
    project = fixture["projects"]["HRB"]
    actor = {"kind": "agent", "agent": "helper", "session": "check"}
    task = admin.call("task_add", project=project, type="task", title="Repaint buoy numbers",
                      desc="Repaint buoy numbers", author=actor)["id"]
    admin.call("task_update", project=project, task=task, status="closed", disposition="rejected",
               reason="Numbers are cast, not painted.", author=actor)
    terminal.resize(160, 48)
    terminal.launch(project=project)
    terminal.ready("Open  All  Archived", loaded=lambda s: "[HRB" in s.splitlines()[0] and loaded_project(s))
    terminal.keys("3")
    row = terminal.wait_row(task, "changed status from", "Rejected")
    assert "Closed" not in row, row
    admin.call("task_update", project=project, task=task, status="planned", reason="Reconsidered.", author=actor)
    terminal.launch(project=project)
    terminal.ready("Open  All  Archived", loaded=lambda s: "[HRB" in s.splitlines()[0] and loaded_project(s))
    terminal.keys("3")
    row = terminal.wait_row(task, "changed status from", "Planned")
    assert "from ✕ Rejected to ○ Planned" in row, row


def check_progress_and_flow(terminal, fixture, admin):
    project = fixture["projects"]["HRB"]
    actor = {"kind": "agent", "agent": "helper", "session": "check"}

    def add(kind, title, **args):
        return admin.call("task_add", project=project, type=kind, title=title, desc=title, author=actor, **args)["id"]

    root = add("task", "Dock inspection")
    children = [add("sub_task", f"Inspect dock {i}", parent=root) for i in range(17)]
    admin.call("task_update", project=project, task=children[-1], status="closed", disposition="completed", author=actor)
    terminal.resize(120, 36)
    terminal.launch(project=project)
    terminal.wait_row(root, "[1/17]", "Dock inspection")
    terminal.keys("Enter")
    terminal.wait_row("Subtasks", "[1/17]")
    terminal.keys("End")
    terminal.wait("More subtasks")
    terminal.open_row("More subtasks")
    terminal.wait("Inspect dock 16")
    terminal.keys("Home")
    terminal.wait_row("Subtasks", "[1/17]")
    admin.call("task_update", project=project, task=children[0], status="closed", disposition="rejected", author=actor)
    terminal.wait_row("Subtasks", "[2/17]")
    terminal.keys("Escape")
    terminal.wait_row(root, "[2/17]")
    key = "harbour-" + "x" * 65 + "end"
    admin.call("flow_start", project=project, task=root, author=actor)
    admin.call("flow_await", project=project, task=root, wait_key=key, reason="Inspect quay", author=actor)
    terminal.keys("5")
    terminal.wait_row(root, "◐ Waiting")
    terminal.keys("Enter")
    terminal.wait("WAIT [")
    terminal.wait("Flow timeline  2")
    screen = terminal.wait("[WAIT]")
    assert key in screen and "Inspect quay" in screen, screen
    terminal.resize(80, 24)
    terminal.keys("End")
    screen = terminal.wait("[WAIT]")
    assert key in "".join(screen.replace("│", "").split()), screen
    terminal.resize(160, 48)
    critical = add("defect", "Cracked joint", severity="critical", evidence="Joint separates", blocking=True)
    ordinary = add("task", "Wait for supplies")
    for task in (critical, ordinary):
        admin.call("task_update", project=project, task=task, status="blocked", reason="Order spares", author=actor)
    terminal.launch(project=project)
    terminal.wait_row(critical, "Critical", "Blocked")
    terminal.keys("1")
    assert "■" not in terminal.wait_row(critical, "Critical")
    assert "Critical" not in terminal.wait_row(ordinary, "Blocked").split("│")[0]
    terminal.keys("p", "1")
    terminal.wait_row(critical, "Critical")
    terminal.keys("4")
    terminal.wait_row("ATL-T-1", "Chart the approach")
    terminal.keys("g")
    terminal.wait_row(critical, "Critical", "Blocked")
    assert "Critical" not in terminal.wait_row(ordinary, "Blocked").split("│")[0]
    moving = add("task", "Repoint the crane")
    admin.call("task_update", project=project, task=moving, status="in-progress", author=actor)
    terminal.launch(project=project)
    terminal.wait_row(moving, "Repoint the crane", "In progress")
    terminal.keys("1")
    terminal.wait_row(moving, "Repoint the crane", "unassigned")


def exercise(binary, directory, stack):
    server = stack.enter_context(ExitStack())
    cli, admin, fixture = seed(binary, directory, server)
    terminal = Terminal(stack, directory, binary, cli[2])
    check_shell(terminal, fixture)
    check_start_directory(terminal, fixture, directory)
    check_needs(terminal, fixture, binary, directory, stack)
    check_pointer(terminal, fixture)
    check_text_fields(terminal, fixture["projects"]["BCN"], fixture)
    check_search(terminal, fixture, admin)
    check_project_and_workspace_pages(terminal, fixture, admin)
    check_task_refresh(terminal, fixture, admin)
    check_read_error(terminal, fixture)
    check_offline_start(terminal)
    check_offline_retry(terminal)
    check_register(terminal, directory, admin)
    check_decisions(terminal, fixture, admin)
    check_decisions_and_history(terminal, fixture, admin)
    check_timeline(terminal, fixture, admin)
    check_rejected_timeline(terminal, fixture, admin)
    check_task_layers(terminal, fixture, admin)
    server = check_search_settings(terminal, fixture, cli, directory, server, stack)
    check_reconnect(terminal, fixture, admin, cli, directory, server, stack)
    check_restoration(terminal)


if __name__ == "__main__":
    binary = str(Path(sys.argv[1]).resolve(strict=True))
    check_removals_and_docs(binary)
    with tempfile.TemporaryDirectory(prefix="ot-") as temp, ExitStack() as stack:
        exercise(binary, Path(temp).resolve(), stack)
    with tempfile.TemporaryDirectory(prefix="ot-") as temp, ExitStack() as stack:
        directory = Path(temp).resolve()
        cli, admin, fixture = seed(binary, directory, stack)
        terminal = Terminal(stack, directory, binary, cli[2])
        ready_search(admin,fixture)
        check_progress_and_flow(terminal, fixture, admin)
        check_scopes_and_row_actions(terminal, fixture, admin)
        check_search_targets(terminal, fixture, admin)
    print("Terminal shell, layers, search, decision, history, refresh, register and restoration checks passed.")
