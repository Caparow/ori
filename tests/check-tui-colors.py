"""Check the TUI palette roles, their contrast and terminal restoration through a private tmux server."""
from contextlib import ExitStack
from pathlib import Path
import fcntl
import subprocess
import sys
import os
import pty
import select
import signal
import socket
import tempfile
import termios
import time


from support import terminal as tui
from support.terminal import SIZES
from support.daemon import start_daemon
from support.terminal_colors import (
    PALETTES, cells, check_layout, check_observed_pairs, check_rgb, check_terminal,
)

EMPTY = "No projects yet"
BACKGROUND_QUERY = b"\x1b]11;?\x1b\\\x1b[c"
DEVICE_ATTRIBUTES = b"\x1b[?62;22c"
WHITE_REPLY = b"\x1b]11;rgb:ffff/ffff/ffff\x1b\\"
BLACK_REPLY = b"\x1b]11;rgb:0000/0000/0000\x07"
PTY_ROWS, PTY_COLUMNS = 24, 80
PTY_SECONDS = 12
MAX_SILENT_WAIT_SECONDS = 1
QUERY_SECONDS = 0.1
ENTER_SCREEN = b"\x1b[?1049h"
LEAVE_SCREEN = b"\x1b[?1049l"
AUTO_ENVIRONMENTS = (
    ({"COLORFGBG": "15;0"}, None, "dark"),
    ({"COLORFGBG": "0;15"}, None, "light"),
    ({"NO_COLOR": "1", "COLORFGBG": "0;15"}, None, "terminal"),
    ({"TERM": "xterm", "COLORTERM": None, "COLORFGBG": "0;15"}, None, "terminal"),
    ({"ORI_THEME": "terminal", "COLORFGBG": "0;15"}, None, "terminal"),
    ({"ORI_THEME": "light", "COLORFGBG": "15;0"}, None, "light"),
    ({"ORI_THEME": "light"}, "dark", "dark"),
    ({"ORI_THEME": "", "COLORFGBG": "0;15"}, None, "light"),
)


def canvas_code(theme):
    return "48;2;" + ";".join(map(str, PALETTES[theme]["canvas"]))


class PtySession:
    """The TUI on a pseudo-terminal whose replies this check writes itself."""

    def __init__(self, stack, binary, port, home, queued, before_exec, *options, **variables):
        self.master, self.slave = pty.openpty()
        stack.callback(os.close, self.master)
        stack.callback(os.close, self.slave)
        termios.tcsetwinsize(self.slave, (PTY_ROWS, PTY_COLUMNS))
        self.settings = termios.tcgetattr(self.slave)
        if queued:
            self.send(queued)
        environment = {"HOME": str(home), "ORI_HOME": str(home / "ori"), "PATH": os.environ["PATH"],
                       "TERM": "xterm-256color", "LANG": "en_US.UTF-8", "ORI_ANIMATION": "off", **variables}
        if profile := os.environ.get("LLVM_PROFILE_FILE"):
            environment["LLVM_PROFILE_FILE"] = profile
        self.process = subprocess.Popen([binary, "--port", str(port), "tui", *options], env=environment,
                                        stdin=self.slave, stdout=self.slave, stderr=self.slave,
                                        start_new_session=True, preexec_fn=before_exec)
        stack.callback(self.stop)
        self.output = b""

    def stop(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait(timeout=PTY_SECONDS)

    def read(self, done, failure):
        deadline = time.monotonic() + PTY_SECONDS
        while not done():
            assert time.monotonic() < deadline, (failure, self.output)
            if select.select([self.master], [], [], 0.05)[0]:
                self.output += os.read(self.master, 65536)

    def wait(self, data):
        self.read(lambda: data in self.output, f"Missing {data!r}")

    def send(self, data):
        written = os.write(self.master, data)
        assert written == len(data), "short write to pseudo-terminal"

    def quit(self):
        """`q` quits only while no earlier input opened a layer that takes text."""
        self.send(b"q")
        self.restored("q did not quit")

    def restored(self, failure):
        """The TUI ends with success, out of the alternate screen and with the first terminal settings."""
        self.read(lambda: self.process.poll() is not None, failure)
        assert self.process.returncode == 0, (self.process.returncode, self.output)
        self.wait(LEAVE_SCREEN)
        assert termios.tcgetattr(self.slave) == self.settings, "terminal settings not restored"


def redirect_stdin_to_tty():
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)
    with open("/dev/tty", "rb") as tty:
        os.dup2(tty.fileno(), 0)


def check_background_query(binary, port, home):
    """The default theme follows the reported background, waits a bounded time and keeps the replies out of the UI."""
    for name, replies, theme in (
        ("white", WHITE_REPLY + DEVICE_ATTRIBUTES, "light"),
        ("black", BLACK_REPLY + DEVICE_ATTRIBUTES, "dark"),
        ("no OSC 11", DEVICE_ATTRIBUTES, "dark"),
        ("malformed", b"\x1b]11;white\x07" + DEVICE_ATTRIBUTES, "dark"),
        ("alpha", b"\x1b]11;rgba:ffff/ffff/ffff/ffff\x07" + DEVICE_ATTRIBUTES, "light"),
        ("silent", b"", "dark"),
    ):
        with ExitStack() as stack:
            session = PtySession(stack, binary, port, home, b"", None)
            session.wait(BACKGROUND_QUERY)
            asked = time.monotonic()
            session.send(replies)
            session.wait(canvas_code(theme).encode())
            if not replies:
                waited = time.monotonic() - asked
                assert waited < MAX_SILENT_WAIT_SECONDS, f"{waited:.2f} s without a reply before the first frame"
                session.send(WHITE_REPLY + DEVICE_ATTRIBUTES)
            session.quit()
            other = "light" if theme == "dark" else "dark"
            assert canvas_code(other).encode() not in session.output, name
    for options, variables in ((("--theme", "dark"), {}), ((), {"COLORFGBG": "15;0"})):
        with ExitStack() as stack:
            session = PtySession(stack, binary, port, home, b"", None, *options, **variables)
            session.wait(canvas_code("dark").encode())
            session.quit()
            assert BACKGROUND_QUERY not in session.output, (options, variables)
    for number in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        with ExitStack() as stack:
            started = time.monotonic()
            session = PtySession(stack, binary, port, home, b"", None)
            session.wait(ENTER_SCREEN)
            session.wait(BACKGROUND_QUERY)
            assert canvas_code("dark").encode() not in session.output
            session.process.send_signal(number)
            elapsed = time.monotonic() - started
            session.restored(f"{number.name} during the query did not end the TUI")
            assert elapsed < QUERY_SECONDS, f"{number.name} may have missed the query after {elapsed:.3f}s"
    with ExitStack() as stack:
        session = PtySession(stack, binary, port, home, b"\x04", None)
        session.wait(BACKGROUND_QUERY)
        session.send(WHITE_REPLY + DEVICE_ATTRIBUTES)
        session.wait(canvas_code("light").encode())
        session.quit()
    with ExitStack() as stack:
        session = PtySession(stack, binary, port, home, b"\x1b[\n", None, "--theme", "dark")
        session.wait(canvas_code("dark").encode())
        session.quit()
    if sys.platform == "darwin":
        with ExitStack() as stack:
            session = PtySession(stack, binary, port, home, b"", redirect_stdin_to_tty)
            session.wait(ENTER_SCREEN)
            session.wait(LEAVE_SCREEN)
            session.wait(b"ori tui cannot read keys from this stdin; run it without redirecting stdin")
            exit_code = session.process.wait(timeout=PTY_SECONDS)
            assert exit_code == 2, session.output
            # macOS revokes the slave on session exit and can set PENDIN itself.
            restored = termios.tcgetattr(session.master)
            restored[3] &= ~termios.PENDIN
            session.settings[3] &= ~termios.PENDIN
            assert restored == session.settings, "terminal settings not restored"


def check_default_theme(binary):
    """Without --theme the TUI picks its theme from ORI_THEME, the environment and the terminal background."""
    width, height = SIZES[0]
    size = f"{width}x{height}"
    with tempfile.TemporaryDirectory(prefix="ot-auto-") as tmp, ExitStack() as stack:
        directory = Path(tmp).resolve()
        port = start_daemon(stack, binary, directory / "empty-registry", os.environ)[2]
        check_background_query(binary, port, directory)
        terminal = tui.Terminal(stack, directory, binary, port)
        terminal.resize(width, height)
        for variables, option, theme in AUTO_ENVIRONMENTS:
            terminal.launch(theme=option, variables=variables)
            capture = terminal.ready(EMPTY)
            if theme == "terminal":
                check_terminal("empty", size, capture, True)
            else:
                check_rgb(theme, "empty", size, capture, {})
        expected = tui.plain_capture(capture)
        terminal.launch(theme=None)
        capture = terminal.ready(EMPTY)
        theme = next((name for name in PALETTES if canvas_code(name) in capture), None)
        assert theme, "tmux background: neither RGB palette is on screen"
        check_rgb(theme, "empty", size, capture, {})
        assert tui.plain_capture(capture) == expected, tui.plain_capture(capture)
        print(f"tmux background query gave the {theme} theme", flush=True)
        terminal.finish()
    invalid = subprocess.run([binary, "tui"], env={**os.environ, "ORI_THEME": "bogus"}, capture_output=True, text=True, timeout=15)
    assert invalid.returncode and "invalid value 'bogus'" in invalid.stderr and "auto" in invalid.stderr, invalid.stderr
    print("default theme selection passed", flush=True)


def main():
    binary = str(Path(sys.argv[1]).resolve(strict=True))
    check_default_theme(binary)
    for theme in tui.THEMES:
        observed = {}
        for width, height in SIZES:
            with tempfile.TemporaryDirectory(prefix="ot-color-") as tmp, ExitStack() as stack:
                directory = Path(tmp).resolve()
                cli, admin, fixture = tui.seed(binary, directory, stack)
                admin.call("flow_budget_adopt", project=fixture["projects"]["BCN"], task=fixture["ids"]["BCN"]["paused"],
                           used=3, author={"kind": "owner"})
                tui.ready_search(admin, fixture)
                empty_cli = start_daemon(stack, binary, directory / "empty-registry", os.environ)
                disconnected = stack.enter_context(socket.socket())
                disconnected.bind(("127.0.0.1", 0))
                disconnected_port = disconnected.getsockname()[1]
                terminal = tui.Terminal(stack, directory, binary, cli[2])
                empty = Path(fixture["projects"]["HRB"])
                renamed = empty.with_suffix(".moved")
                terminal.resize(width, height)
                size = f"{width}x{height}"

                def check(view, heading, hint="", *, technical=False):
                    if view == "timeline":
                        capture = tui.newest_day_capture(terminal, admin, project=fixture["projects"]["BCN"])
                    elif view == "tree":
                        capture = terminal.project_ready()
                    elif view == "projects":
                        capture = terminal.ready(heading, loaded=tui.project_picker)
                    elif view == "decisions":
                        capture = terminal.decisions_ready()
                    elif view == "all-flows":
                        capture = terminal.ready(heading, loaded=lambda s: "1/" in s.splitlines()[-1]
                                                 and all(label in s.splitlines()[1] for label in ("Active", "Waiting", "Running")))
                    else:
                        capture = terminal.ready(heading, hint)
                    screen = tui.plain_capture(capture)
                    check_layout(view, cells(capture), width, theme)
                    tui.check_capture(screen, fixture, width, technical=technical)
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
                check("decision-confirm", f"Record “Berth 1” for {ids['many_options']}?", "Ctrl+S record answer")
                terminal.keys("Escape")
                terminal.wait("option 1 of 25")
                terminal.keys("w")
                check("decision-written", "Written answer", "Ctrl+S record answer")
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
                check("keys", "Keys", "Esc close")
                terminal.launch(project=fixture["projects"]["BCN"], theme=theme)
                terminal.project_ready()
                tui.open_lantern_search(terminal, fixture)
                check("search", "/ lantern▏", "Enter open")
                terminal.keys("Escape")
                terminal.project_ready()
                terminal.keys("3")
                terminal.wait(tui.TIMELINE_ZONE)
                check("timeline", tui.TIMELINE_ZONE)
                terminal.keys("i")
                check("timeline-details", "Recorded ", technical=True)
                terminal.keys("f")
                check("timeline-filter", "Filters", tui.TIMELINE_FILTER_HINT)
                terminal.launch(project=fixture["projects"]["BCN"], theme=theme)
                check("tree", "Release the harbour beacon")
                terminal.filter_tasks("lantern")
                check("tree-filter", "ancestors dimmed")
                terminal.keys("X")
                terminal.ready("Open", loaded=tui.loaded_project)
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
                check("all-tasks", "Open  All  Archived", "/")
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
                check("archive", "Archive is not available yet:", "Esc cancel")
                terminal.keys("Escape")
                terminal.gone("Archive is not available yet:")
                terminal.keys("s")
                check("status", "was ◐ In progress")
                terminal.keys("Right", "Right", "Right")
                terminal.wait("Closed as")
                terminal.keys("Enter")
                root = fixture["ids"]["BCN"]["root"]
                terminal.wait("open decision")
                check("status-refused", f"Ori did not close {root}.", "Enter retry")
                terminal.keys("Escape")
                terminal.wait("Discard changes?")
                terminal.keys("Enter")
                terminal.gone("Discard changes?")
                terminal.keys("e")
                check("edit", "set when the task was created", "Ctrl+S save")
                terminal.keys("Escape")
                terminal.gone("set when the task was created")
                terminal.keys("a","l")
                check("link", "to another task", "Ctrl+S link")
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
                check("form", "Colour draft", "Ctrl+S create")
                terminal.keys("Escape")
                check("discard", "Discard changes?", "Enter discard")
                terminal.keys("Enter")
                terminal.project_ready()
                terminal.keys("p", "R")
                terminal.wait("Register project")
                terminal.keys("C-u")
                terminal.type("no-such-project")
                terminal.keys("C-s")
                check("register", "Give the absolute path of an existing directory.", "Ctrl+S register")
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
    invalid = subprocess.run([binary, "tui", "--theme", "unknown"], capture_output=True, text=True, timeout=15)
    assert invalid.returncode and "invalid value" in invalid.stderr and "light" in invalid.stderr, invalid.stderr


if __name__ == "__main__":
    main()
