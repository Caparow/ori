"""Private state, shutdown with unfinished requests, and admitted writes."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import closing, contextmanager
import fcntl
import http.client
import json
import os
from pathlib import Path
import re
import runpy
import signal
import socket
import sqlite3
import subprocess
import sys
import tempfile
import time
import unittest
from urllib.parse import urlencode
from urllib.request import urlopen

Mcp = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))["Mcp"]
binary = str(Path(sys.argv.pop(1)).resolve(strict=True))


@contextmanager
def daemon(env):
    with subprocess.Popen([binary, "--port", "0", "serve"], env=env, stderr=subprocess.PIPE, text=True) as proc:
        try:
            line = proc.stderr.readline()
            port = re.search(r"127\.0\.0\.1:(\d+)/", line)
            assert port, line
            yield proc, int(port[1]), Mcp([binary, "--port", port[1]])
        finally:
            if proc.poll() is None:
                proc.send_signal(signal.SIGINT)
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    raise


def wait_until(condition):
    end = time.monotonic() + 5
    while not condition():
        assert time.monotonic() < end, condition
        time.sleep(.02)


def stopped(port):
    try:
        with socket.create_connection(("127.0.0.1", port), timeout=1):
            return False
    except ConnectionResetError:
        return False
    except ConnectionRefusedError:
        return True


def opened(pid, directory):
    files = Path(f"/proc/{pid}/fd")
    if files.exists():
        return any(fd.resolve() == directory for fd in files.iterdir())
    names = subprocess.check_output(["lsof", "-nP", "-p", str(pid), "-Fn"], text=True)
    return "n" + str(directory) in names.splitlines()


class Lifecycle(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        self.project = self.root / "project"
        self.project.mkdir()
        self.home = self.root / "registry"
        self.env = dict(os.environ, HOME=str(self.root), ORI_HOME=str(self.home),
                        XDG_CACHE_HOME=str(self.root / "cache"), XDG_STATE_HOME=str(self.root / "state"))

    def test_state(self):
        old = self.root / "cache/ori"
        old.mkdir(parents=True)
        marker = old / "ledger.db"
        marker.write_bytes(b"existing file")
        for state, expected in [("explicit", self.home), ("state", self.root / "state/ori"),
                                ("relative", self.root / ".local/state/ori"), ("unset", self.root / ".local/state/ori")]:
            with self.subTest(state=state):
                env = self.env.copy()
                if state != "explicit":
                    del env["ORI_HOME"]
                if state == "relative":
                    env["XDG_STATE_HOME"] = "invalid"
                if state == "unset":
                    del env["XDG_STATE_HOME"]
                with daemon(env) as (_, _, mcp):
                    mcp.call("project_add", self.project)
                    self.assertTrue((expected / "ledger.db").is_file())
                with daemon(env) as (_, _, mcp):
                    self.assertEqual(mcp.call("project_status", self.project)["project"], str(self.project))
                self.assertEqual(marker.read_bytes(), b"existing file")
                self.assertEqual(list(old.iterdir()), [marker])
        for key in ("ORI_HOME", "HOME"):
            env = self.env.copy()
            del env["ORI_HOME"], env["XDG_STATE_HOME"], env["XDG_CACHE_HOME"]
            env[key] = "relative"
            with self.subTest(key=key):
                result = subprocess.run([binary, "--port", "0", "serve"], env=env, cwd=self.root,
                                        timeout=3, capture_output=True, text=True)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(key + " must be absolute", result.stderr)

    def test_shutdown(self):
        unregistered = self.root / "unregistered"
        unregistered.mkdir()
        for sig in (signal.SIGINT, signal.SIGTERM):
            for mode in ("idle", "sse", "headers", "json", "mcp", "upload"):
                with self.subTest(sig=sig, mode=mode), daemon(self.env) as (proc, port, mcp):
                    mcp.call("project_add", self.project)
                    origin = f"http://127.0.0.1:{port}"
                    with socket.create_connection(("127.0.0.1", port), timeout=5) as client:
                        if mode == "sse":
                            with urlopen(origin + "/admin/api/events", timeout=5) as events:
                                self.assertIn(b"snapshot", events.readline())
                                proc.send_signal(sig)
                                self.assertEqual(proc.wait(timeout=3), 0)
                            continue
                        if mode == "headers":
                            client.sendall(b"POST /mcp HTTP/1.1\r\nHost: ")
                            time.sleep(.15)
                        elif mode != "idle":
                            path = "/mcp" if mode == "mcp" else "/api/ProjectService/projectAdd"
                            content = "application/json"
                            data = json.dumps({"project": str(unregistered)}).encode()
                            if mode == "mcp":
                                data = json.dumps({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
                                    "params": {"name": "project_add", "arguments": {"project": str(unregistered)}}}).encode()
                            if mode == "upload":
                                path = "/admin/api/artifacts/upload?" + urlencode(
                                    dict(project=str(self.project), name="partial", filename="pending.bin"))
                                content, data = "application/octet-stream", bytes(300000)
                            client.sendall((f"POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: {origin}\r\n"
                                            f"Content-Type: {content}\r\nAccept: application/json, text/event-stream\r\n"
                                            "Content-Length: 900000\r\nExpect: 100-continue\r\n\r\n").encode())
                            self.assertIn(b"100 Continue", client.recv(100))
                            client.sendall(data)
                            if mode == "upload":
                                with closing(sqlite3.connect(self.project / ".ori/ledger.db")) as db:
                                    wait_until(lambda: db.execute("SELECT next_offset FROM artifact_uploads").fetchone() == (262144,))
                        proc.send_signal(sig)
                        self.assertEqual(proc.wait(timeout=3), 0)
                    if mode == "upload":
                        with closing(sqlite3.connect(self.project / ".ori/ledger.db")) as db:
                            for table in ("artifact_uploads", "artifact_upload_chunks", "artifact_names"):
                                self.assertEqual(db.execute(f"SELECT count(*) FROM {table}").fetchone(), (0,))
                        self.assertFalse(list((self.project / ".ori/storage/.staging").glob("*")))
                    self.assertFalse((unregistered / ".ori").exists())
                    with closing(sqlite3.connect(self.home / "ledger.db")) as db:
                        self.assertEqual(db.execute("SELECT project FROM projects").fetchall(), [(str(self.project),)])

    def test_response_drain(self):
        for sig in (signal.SIGTERM, signal.SIGINT):
            for check in (self.blocked_write, self.pipelined, self.keepalive, self.slow_reader):
                with self.subTest(sig=sig, check=check.__name__):
                    check(sig)

    def blocked_write(self, sig):
        project = self.root / sig.name
        project.mkdir()
        with daemon(self.env) as (proc, port, mcp), ThreadPoolExecutor(1) as pool:
            guard = os.open(project, os.O_RDONLY)
            try:
                fcntl.flock(guard, fcntl.LOCK_EX)
                pending = pool.submit(mcp.call, "project_add", project)
                wait_until(lambda: opened(proc.pid, project))
                self.assertFalse(pending.done())
                proc.send_signal(sig)
                wait_until(lambda: stopped(port))
                with (self.home / "daemon.lock").open("rb") as lock:
                    with self.assertRaises(BlockingIOError):
                        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            finally:
                os.close(guard)
            pending.result(timeout=5)
            self.assertEqual(proc.wait(timeout=5), 0)
        with daemon(self.env) as (_, _, mcp):
            self.assertEqual(mcp.call("project_status", project)["project"], str(project))

    def keepalive(self, sig):
        with daemon(self.env) as (proc, port, _), closing(http.client.HTTPConnection("127.0.0.1", port, timeout=5)) as client:
            client.request("GET", "/")
            response = client.getresponse()
            self.assertEqual(response.status, 200)
            response.read()
            client.sock.sendall(b"POST /mcp HTTP/1.1\r\nHost: ")
            time.sleep(.15)
            proc.send_signal(sig)
            self.assertEqual(proc.wait(timeout=3), 0)

    def pipelined(self, sig):
        first = self.root / ("first-" + sig.name)
        second = self.root / ("second-" + sig.name)
        first.mkdir()
        second.mkdir()
        with daemon(self.env) as (proc, port, _), socket.create_connection(("127.0.0.1", port), timeout=5) as client:
            def request(project):
                data = json.dumps({"project": str(project)}).encode()
                return (f"POST /api/ProjectService/projectAdd HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n"
                        f"Origin: http://127.0.0.1:{port}\r\nContent-Type: application/json\r\n"
                        f"Content-Length: {len(data)}\r\n\r\n").encode() + data
            guard = os.open(first, os.O_RDONLY)
            try:
                fcntl.flock(guard, fcntl.LOCK_EX)
                client.sendall(request(first) + request(second))
                wait_until(lambda: opened(proc.pid, first))
                proc.send_signal(sig)
                wait_until(lambda: stopped(port))
            finally:
                os.close(guard)
            with http.client.HTTPResponse(client) as response:
                response.begin()
                self.assertEqual(response.status, 200)
                self.assertEqual(json.load(response)["project"], str(first))
            self.assertEqual(proc.wait(timeout=5), 0)
            self.assertFalse((second / ".ori").exists())

    def slow_reader(self, sig):
        with daemon(self.env) as (proc, port, mcp), closing(http.client.HTTPConnection("127.0.0.1", port, timeout=10)) as client:
            mcp.call("project_add", self.project)
            query = urlencode(dict(project=str(self.project), name=sig.name, filename="large.bin"))
            data = bytes(range(256)) * 16384
            client.request("POST", "/admin/api/artifacts/upload?" + query, data,
                           {"Origin": f"http://127.0.0.1:{port}", "Content-Type": "application/octet-stream"})
            response = client.getresponse()
            self.assertEqual(response.status, 200)
            self.assertEqual(json.load(response)["size"], len(data))
            client.sock.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 65536)
            client.request("GET", "/admin/api/artifacts/download?" + query)
            response = client.getresponse()
            self.assertEqual(response.status, 200)
            self.assertEqual(response.read(1), data[:1])
            proc.send_signal(sig)
            wait_until(lambda: stopped(port))
            self.assertEqual(response.read(), data[1:])
            self.assertEqual(proc.wait(timeout=5), 0)


if __name__ == "__main__":
    unittest.main()
