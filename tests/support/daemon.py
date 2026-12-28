"""Start a private Ori daemon and stop it when the caller's ExitStack closes."""
from functools import cached_property
from queue import Empty, Queue
import re
import signal
import subprocess
from threading import Thread

RESERVED_PORTS = frozenset({7319, 7411, 7420})
MAX_PORT = 65535
LOG_LIMIT = 8192
START_SECONDS = 15
EXIT_SECONDS = 10


class Daemon:
    def __init__(self, stack, binary, home, environment, *options, port=0, cwd=None, exit_seconds=None):
        assert 0 <= int(port) <= MAX_PORT and int(port) not in RESERVED_PORTS, port
        self.process = subprocess.Popen(
            [binary, "--port", str(port), "serve", *options], cwd=cwd,
            env=environment if home is None else dict(environment, ORI_HOME=str(home)),
            stdout=subprocess.DEVNULL, stderr=subprocess.PIPE,
        )
        stack.callback(self.process.stderr.close)
        self.announcement = Queue(maxsize=1)
        self.log = b"\n"  # Give the first line the same boundary as subsequent lines.
        reader = Thread(target=self.drain)
        stack.callback(self.stop, reader, EXIT_SECONDS if exit_seconds is None else exit_seconds)
        reader.start()

    def drain(self):
        error = self.process.stderr
        while chunk := error.read1(LOG_LIMIT):
            text = self.log + chunk
            self.log = text[-LOG_LIMIT:]
            if match := re.search(rb"\n(Ori listening on [^\n]*)\n", text):
                self.announcement.put(match[1])
                break
        else:
            self.announcement.put(None)
        while error.read(65536):
            pass

    @cached_property
    def cli(self):
        try:
            line = self.announcement.get(timeout=START_SECONDS)
        except Empty:
            raise TimeoutError(f"Private daemon did not announce its port: {self.log!r}") from None
        assert line is not None, f"Private daemon closed stderr before announcing its port: {self.log!r}"
        port = re.fullmatch(rb"Ori listening on http://127\.0\.0\.1:([1-9]\d{0,4})/", line)
        assert port, line
        actual = port[1].decode()
        requested = int(self.process.args[2])
        assert int(actual) not in RESERVED_PORTS and 0 < int(actual) <= MAX_PORT, line
        assert not requested or requested == int(actual), line
        return [self.process.args[0], "--port", actual]

    def stop(self, reader, timeout):
        try:
            self.process.send_signal(signal.SIGINT)
            self.process.wait(timeout=timeout)
        finally:
            if self.process.poll() is None:
                self.process.kill()
                self.process.wait(timeout=EXIT_SECONDS)
            if reader.ident is not None:
                reader.join(timeout=EXIT_SECONDS)
                assert not reader.is_alive(), "Daemon stderr did not close"


def start_daemon(stack, binary, home, environment, *options):
    return Daemon(stack, binary, home, environment, *options).cli
