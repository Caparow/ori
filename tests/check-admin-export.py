"""Verify task selection downloads, static snapshot imports and shutdown with a slow reader."""
from contextlib import ExitStack, closing, contextmanager
import errno
from hashlib import sha256
from http.client import HTTPConnection
from io import BytesIO
import json
import os
from pathlib import Path
import re
import signal
import socket
import sqlite3
import sys
import tempfile
from zipfile import ZIP_STORED, ZipFile

from support.daemon import Daemon
from support.harness import Mcp, invoke
from support.registration import wait_until
from support.static_snapshot import entry, write


OWNER = {"kind": "owner"}
AUTHOR = {"kind": "agent", "agent": "Ada", "session": "tests"}
TICKET = "SRC-T-1"
PHASE = "SRC-M-2"
FINDING = "SRC-D-3"
OUTSIDE = "SRC-T-4"
LINK = "https://example.invalid/reference"
DESCRIPTION = "界" * 5000 + " Full description\n![image](https://example.invalid/image)"
LOG = "é" * 9000 + " Full log"
FIRST = "2026-04-01T00:00:00.000000001Z"
LAST = "2026-04-01T00:00:00.000000002Z"


def state(project):
    base = project / ".ori"
    with closing(sqlite3.connect((base / "ledger.db").as_uri() + "?mode=ro", uri=True)) as db:
        rows = tuple(db.iterdump())
    return rows, {p: p.read_bytes() for p in (base / "storage").rglob("*") if p.is_file()}


def unpack(data, manifest, expected, directory=None):
    with ZipFile(BytesIO(data)) as archive:
        assert all(i.compress_type == ZIP_STORED for i in archive.infolist())
        paths = archive.namelist()
        assert len(paths) == len(set(paths)) == len(expected) + 1, paths
        paths.remove(manifest)
        assert all(re.fullmatch(r"files/[0-9]+/data\.bin", p) for p in paths), paths
        assert sorted(archive.read(p) for p in paths) == sorted(expected)
        if directory is not None:
            archive.extractall(directory)
        return archive.read(manifest).decode()


def records(data):
    with ZipFile(BytesIO(data)) as archive:
        header, *rows = map(json.loads, archive.read("snapshot.jsonl").splitlines())
    assert header == {"version": 1}
    return rows


class Exports:
    def __init__(self, stack, binary, root):
        self.root = root
        self.server = Daemon(stack, binary, root / "home", os.environ, cwd=root)
        self.port = int(self.server.cli[2])
        self.api = Mcp(self.server.cli)
        self.src = self.project("SRC")

    def project(self, key):
        path = self.root / key
        path.mkdir()
        self.api.call("project_add", path, key=key)
        return path

    def change(self, op, task, **fields):
        return self.api.call(op, self.src, task=task, author=OWNER, **fields)

    def picks(self, *tasks):
        return [dict(task=t, if_revision=self.api.call("task_show", self.src, task=t)["revision"]) for t in tasks]

    def request(self, kind, items):
        return dict(project=str(self.src), format=kind, items=items)

    @contextmanager
    def post(self, payload, **headers):
        with closing(HTTPConnection("127.0.0.1", self.port, timeout=15)) as conn:
            conn.connect()
            conn.sock.setsockopt(socket.SOL_SOCKET, socket.SO_RCVBUF, 65536)
            body = payload if isinstance(payload, bytes) else json.dumps(payload).encode()
            conn.request("POST", "/admin/api/tasks/export", body,
                         {"Origin": f"http://127.0.0.1:{self.port}", "Content-Type": "application/json", **headers})
            with conn.getresponse() as response:
                yield response

    def refuse(self, payload, expected, name="", **headers):
        with self.post(payload, **headers) as res:
            assert "Content-Disposition" not in res.headers
            if isinstance(expected, int):
                assert res.status == expected, (res.status, res.read(500))
                return
            status = {"invalid_argument": 400, "not_found": 404, "unregistered_project": 404, "conflict": 409}
            assert res.headers.get_content_type() == "application/json", (res.status, res.read(500))
            error = json.load(res)
            assert res.status == status[expected] and error["code"] == expected, error
            assert error["message"] and name in error["message"] and error["fix"], error

    def download(self, kind, items):
        with self.post(self.request(kind, items)) as res:
            assert res.status == 200, (res.status, res.read(500))
            mime, suffix = ("text/markdown; charset=utf-8", "md") if kind == "summary" else ("application/zip", "zip")
            assert res.headers["Content-Type"] == mime
            assert res.headers["Content-Disposition"] == f'attachment; filename="ori-{kind}.{suffix}"'
            assert res.headers["Cache-Control"] == "no-store"
            assert "default-src 'none'" in res.headers["Content-Security-Policy"]
            data = res.read()
            assert len(data) == int(res.headers["Content-Length"]) > 0
            return data

    def admission(self):
        other = self.project("OTHER")
        foreign = self.api.add_task(other, "Foreign", "")
        task = self.api.add_task(self.src, "Temporary", "")
        question = self.api.add_task(self.src, "Open", "", kind="decision", parent=task)
        first, stale, decision = self.picks(TICKET, task, question)
        self.change("task_update", task, title="Changed")
        payload = self.request("summary", [first])
        before = state(self.src)
        self.refuse(payload, 403, Origin="https://example.invalid")
        self.refuse(payload, 403, Host="example.invalid")
        self.refuse(payload, 415, **{"Content-Type": "text/plain"})
        self.refuse(b"{", 400)
        self.refuse(json.dumps(payload).encode() + b" " * (2 ** 21), 413)
        self.refuse(dict(payload, format="pdf"), 422)
        self.refuse(dict(payload, more=True), 422)
        self.refuse([str(self.src), "summary", [first]], 422)
        self.refuse(dict(payload, format={"summary": None}), 422)
        self.refuse(dict(payload, items=[[TICKET, first["if_revision"]]]), 422)
        self.refuse(dict(payload, project=str(self.root)), "unregistered_project")
        self.refuse(dict(payload, project=str(self.src) + "/"), "invalid_argument")
        self.refuse(dict(payload, items=[]), "invalid_argument")
        for row, code in [
            (dict(task=TICKET), 422), (dict(first, extra=1), 422),
            (dict(stale, if_revision=0), "invalid_argument"), (dict(stale, if_revision=2 ** 53), "invalid_argument"),
            (first, "invalid_argument"), (decision, "invalid_argument"), (stale, "conflict"),
            (dict(stale, task=foreign), "not_found"), (dict(stale, task="SRC-T-99999"), "not_found"),
        ]:
            self.refuse(dict(payload, items=[first, row]), code)
        assert state(self.src) == before

    def seed(self):
        source = self.root / "input"
        files = []
        for n, (name, owner) in enumerate([("proof", "task"), ("proof", None), ("proof", "other"),
                                            ("retired", "task"), ("replaced", "task")]):
            path = source / "files" / str(n) / "data.bin"
            path.parent.mkdir(parents=True)
            path.write_bytes(f"published-{n}".encode())
            files.append((path, name, owner))
        rows = [
            entry("task", "Release", desc=DESCRIPTION, tags=["test"], requirements=["Verify signs"], author=AUTHOR,
                  history=[dict(status="blocked", recorded_at=FIRST, author=OWNER),
                           dict(status="planned", reason="Resume", recorded_at=LAST, author=AUTHOR)]),
            entry("phase", "Phase", type="milestone", parent="task"),
            entry("finding", "Finding", type="defect", parent="task",
                  finding=dict(kind="defect", severity="high", affected="phase", artifact="proof-0")),
            entry("other", "Unselected", parent="task", desc="Never include this description"),
            dict(record="budget", owner="task", initial=1, used=2, cap=3),
            dict(record="flow", owner="phase", state="paused", checkpoint="Run complete"),
            dict(record="pass", owner="phase", round=2, key="review", assignment="Review results", outcome="Agreed"),
            *(dict(record="log", owner="task", text=f"Pin {i}", artifact=f"proof-{i}", author=OWNER)
              for i in range(len(files))),
        ]
        invoke(self.server.cli, self.src, "project", "import", write(source, rows, files))
        self.change("task_link", TICKET, targets=[OUTSIDE], relation="relate")
        self.change("task_update", TICKET, acceptance="Review checks", assignee="Engineer", next="Ship release")
        self.change("task_log", TICKET, text=LOG, working_revision="reviewed-revision")
        moved = self.api.add_task(self.src, "Moved", "", kind="milestone")
        self.change("task_log", moved, text="Phase evidence")
        self.change("task_move", moved, parent=TICKET)
        self.change("task_note", TICKET, text="Owner note")
        question = self.api.add_task(self.src, "Choose", "Select option", kind="decision",
                                     parent=PHASE, options=["First", "Second"])
        self.change("task_answer", question, answer=2, reason="Agreed choice")
        pending = self.api.add_task(self.src, "Pending", "Open question", kind="decision", parent=TICKET)
        items = self.picks(moved, FINDING, PHASE, TICKET)
        versions = [self.api.call("artifact_show", self.src, task=TICKET, name=name)["revision"]
                    for name in ("proof", "retired", "replaced")]
        path = self.src / "live"
        path.write_bytes(b"current")
        self.api.call("artifact_add", self.src, name="proof", task=TICKET, author=AUTHOR,
                      file=str(path), if_revision=versions[0])
        self.change("artifact_remove", TICKET, name="retired", if_revision=versions[1])
        self.change("artifact_link", TICKET, name="replaced", if_revision=versions[2], location=LINK)
        self.change("artifact_link", TICKET, name="linked", location=path.name)
        path.write_bytes(b"changed")
        assert items == self.picks(moved, FINDING, PHASE, TICKET)
        return items, question, pending, [path.read_bytes() for path, _, _ in files] + [b"current", b"changed"]

    def restore(self, data, expected, key, entries):
        target = self.project(key)
        source = self.root / f"unpacked-{key}"
        text = unpack(data, "snapshot.jsonl", expected, source)
        receipt = dict(project=str(target), entries=entries, artifacts=len(expected), sha256=sha256(text.encode()).hexdigest())
        for _ in range(2):
            assert json.loads(invoke(self.server.cli, target, "project", "import", source, "--json")) == receipt
        return target

    def formats(self, items, question, pending, expected):
        before = state(self.src)
        summary = self.download("summary", items).decode()
        handoff = unpack(self.download("handoff", items), "handoff.md", expected)
        for text in (summary, handoff):
            for value in (TICKET, PHASE, FINDING, OUTSIDE, question, pending, "Verify signs", "Review checks",
                          "Engineer", "Ship release", "Full description", "Run complete", "proof", "linked"):
                assert value in text, value
            assert "Never include this description" not in text
            lines = [line for line in text.splitlines() if "https://example.invalid/image" in line]
            assert lines and all(line.startswith("    ") for line in lines)
        assert LOG not in summary
        for value in [LOG, "reviewed-revision", "Owner note", "Phase evidence", "Agreed choice", LINK,
                      "Review results", "Ada", *(sha256(data).hexdigest() for data in expected)]:
            assert value in handoff, value[:80]

        data = self.download("snapshot", items)
        rows = records(data)
        entries = {r["id"]: r for r in rows if r["record"] == "entry"}
        assert entries.keys() == {p["task"] for p in items} | {question, pending}
        task = entries[TICKET]
        assert task["desc"] == DESCRIPTION and task["requirements"] == ["Verify signs"]
        assert [(h["recorded_at"], h["author"]) for h in task["history"]] == [(FIRST, OWNER), (LAST, AUTHOR)]
        assert not entries[PHASE].get("history")
        event = self.api.call("task_history", self.src, task=question)["events"][0]
        answer = entries[question]["decision"]["answer"]
        assert answer == dict(value=2, author=OWNER, recorded_at=event["recorded_at"], reason="Agreed choice")
        passes = [r for r in rows if r["record"] == "pass"]
        assert passes == [dict(record="pass", owner=PHASE, round=2, key="review", assignment="Review results", outcome="Agreed")]
        assert any(r["record"] == "log" and r["text"] == LOG and r["author"] == OWNER for r in rows)
        target = self.restore(data, expected, "DST", len(entries))
        self.imported(target, expected)
        for selection in ([TICKET], [PHASE]):
            partial = records(self.download("snapshot", self.picks(*selection)))
            assert not any(r["record"] in {"budget", "pass"} for r in partial)
            primary = next(r for r in partial if r["record"] == "entry")
            assert primary["id"] == selection[0] and not primary.get("parent")
        assert state(self.src) == before

    def imported(self, project, expected):
        def read(op, **fields):
            return self.api.call(op, project, **fields)

        ids = {r["title"]: r["id"] for r in read("task_list")["items"]}
        assert set(ids) == {"Release", "Phase", "Moved", "Choose", "Pending", "Finding"}
        task, phase = ids["Release"], ids["Phase"]
        root = read("task_show", task=task)
        assert root["tags"] == ["test"] and root["author"] == AUTHOR and root["notes"] == [dict(text="Owner note", author=OWNER)]
        assert read("task_show", task=phase)["parent"] == task
        assert read("task_show", task=ids["Pending"])["resolution"] == "open"
        decision = read("task_show", task=ids["Choose"])
        assert decision["parent"] == phase and decision["answerer"] == OWNER and decision["answer"] == "Second"
        note, = read("task_show", task=ids["Moved"])["notes"]
        assert note["author"] == OWNER and "Phase evidence" in note["text"]
        flow = read("flow_status", task=phase)
        assert flow["checkpoint"] == "Run complete" and flow["budget"]["used"] == 2

        current = {r["name"]: r for r in read("artifact_list", task=task, direct=True)["items"]}
        assert current.keys() == {"proof", "linked"} and current["proof"]["author"] == AUTHOR
        pins = {e["text"]: e["artifact"] for e in read("timeline", task=task, event=["log"])["items"] if "artifact" in e}
        finding = read("task_show", task=ids["Finding"])
        assert finding["affected"] == phase and finding["severity"] == "high"
        assert finding["artifact"]["revision"] == pins["Pin 0"]["revision"] < current["proof"]["revision"]
        assert pins["Pin 0"]["task_id"] == task and pins["Pin 1"]["name"] == "proof"
        logs = self.api.call("timeline", self.src, task=TICKET, event=["log"])["items"]
        revisions = {e["text"]: e["artifact"]["revision"] for e in logs if "artifact" in e}
        for i, (owner, name) in enumerate([(OUTSIDE, "proof"), (TICKET, "retired"), (TICKET, "replaced")], 2):
            mapped = pins[f"Pin {i}"]["name"]
            assert owner in mapped and name in mapped and str(revisions[f"Pin {i}"]) in mapped, mapped
        assert all(not pins[f"Pin {i}"].get("task_id") for i in range(1, 5))
        artifacts = [pins[f"Pin {i}"] for i in range(5)] + [current["proof"], current["linked"]]
        for proof, raw in zip(artifacts, expected, strict=True):
            assert proof["source"] == "stored" and proof["sha256"] == sha256(raw).hexdigest()
            assert Path(proof["path"]).is_relative_to(project / ".ori/storage") and Path(proof["path"]).read_bytes() == raw

    def archive(self):
        root = self.api.add_task(self.src, "Archive", "")
        child = self.api.add_task(self.src, "Child", "", parent=root, kind="sub_task")
        tip = self.api.add_task(self.src, "Tip", "", parent=child, kind="backlog_item")
        self.change("task_archive", root, archive_disposition="cancelled")
        for selection in ([child], [tip, root]):
            self.refuse(self.request("snapshot", self.picks(*selection)), "invalid_argument")
        archived = self.download("snapshot", self.picks(tip, child, root))
        target = self.restore(archived, [], "ARC", 3)
        branch = self.api.call("task_list", target, view="archived")["items"]
        assert [(r["title"], r["parent"]) for r in branch] == [("Archive", None), ("Child", "ARC-T-1"), ("Tip", "ARC-S-2")]
        rejected = self.api.add_task(self.src, "Rejection", "")
        self.api.add_task(self.src, "Ignored", "", kind="decision", parent=rejected)
        hidden = self.api.add_task(self.src, "Hidden", "", parent=rejected)
        self.change("task_update", rejected, status="closed", disposition="rejected")
        self.refuse(self.request("snapshot", self.picks(hidden)), "invalid_argument")
        control = self.restore(self.download("snapshot", self.picks(rejected)), [], "REJ", 2)
        assert self.api.call("task_show", control, task="REJ-Q-2")["historical"]
        complete = self.api.add_task(self.src, "Completed", "")
        self.change("task_update", complete, status="closed", disposition="completed")
        self.api.add_task(self.src, "Unanswered", "", kind="decision", parent=complete)
        self.refuse(self.request("snapshot", self.picks(complete)), "invalid_argument")

    def files(self):
        self.src = self.project("FILES")
        task = self.api.add_task(self.src, "Review", "", kind="pull_request")
        path = self.src / "sample"
        path.write_bytes(b"sample")
        self.change("artifact_link", task, name="attachment", location=path.name)
        picks = self.picks(task)
        unpack(self.download("snapshot", picks), "snapshot.jsonl", [b"sample"])
        self.change("task_log", task, text="Referenced link", artifact="attachment")
        picks = self.picks(task)
        path.write_bytes(b"modified")
        assert "attachment" in unpack(self.download("handoff", picks), "handoff.md", [b"modified"])
        self.refuse(self.request("snapshot", picks), "invalid_argument", "attachment")
        assert not (self.src / ".ori/storage").exists()

        def unavailable(name, location):
            selected = self.api.add_task(self.src, name, "")
            self.change("artifact_link", selected, name=name, location=location)
            items = self.picks(selected)
            assert name in self.download("summary", items).decode()
            for kind in ("handoff", "snapshot"):
                self.refuse(self.request(kind, items), "invalid_argument", name)

        nested = self.src / "nested"
        nested.mkdir()
        self.api.call("project_add", nested, key="INSIDE")
        (nested / "file").touch()
        unavailable("registered", "nested/file")
        self.api.call("project_remove", nested)
        unavailable("unregistered", "nested/file")
        (self.src / "alias").symlink_to(path)
        (self.root / "outside").touch()
        unavailable("symlink", "alias")
        unavailable("traversal", "../outside")
        unavailable("database", ".ori/ledger.db")
        (self.src / "another").hardlink_to(path)
        unavailable("multiple", "sample")
        unavailable("missing", "absent")

        owner = self.api.add_task(self.src, "Outside move", "")
        proof = self.change("artifact_add", owner, name="binary", filename="proof.bin", bytes_base64="YWJj")
        issue = self.api.add_task(self.src, "Move this", "", kind="defect", artifact_owner=owner, artifact="binary")
        self.change("task_log", issue, text="Event pin", artifact="binary", artifact_owner=owner)
        destination = self.project("MOVED")
        moved = self.change("task_move", issue, root=True, to_project=str(destination))
        for kind in ("handoff", "snapshot"):
            self.refuse(dict(project=str(destination), format=kind, items=[dict(task=moved["id"], if_revision=moved["revision"])]),
                        "invalid_argument", "binary")
        Path(proof["path"]).write_bytes(b"xyz")
        assert "binary" in self.download("summary", self.picks(owner)).decode()
        for kind in ("handoff", "snapshot"):
            self.refuse(self.request(kind, self.picks(owner)), "invalid_argument", "binary")

    def drain(self):
        task = self.api.add_task(self.src, "Large", "")
        data = bytes(range(256)) * 32768
        path = self.src / "large.bin"
        path.write_bytes(data)
        original = self.change("artifact_add", task, name="large", file=str(path))
        picks = self.picks(task)
        payload = self.request("snapshot", picks)
        with self.post(payload) as slow:
            assert slow.status == 200 and slow.read(1) == b"P"
            with self.post(payload) as interrupted:
                assert interrupted.status == 200 and interrupted.read(1) == b"P"
            self.api.call("artifact_delete", self.src, author=OWNER,
                          items=[dict(task=task, name="large", if_revision=original["revision"])])
            assert not Path(original["path"]).exists()
            path.write_bytes(b"replacement")
            self.change("artifact_add", task, name="large", file=str(path))
            unpack(self.download("snapshot", self.picks(task)), "snapshot.jsonl", [b"replacement"])

            def stopped():
                with socket.socket() as sock:
                    sock.settimeout(1)
                    return sock.connect_ex(("127.0.0.1", self.port)) == errno.ECONNREFUSED

            process = self.server.process
            process.send_signal(signal.SIGINT)
            wait_until(stopped, "daemon still accepting connections")
            assert process.poll() is None
            content = b"P" + slow.read()
            assert len(content) == int(slow.headers["Content-Length"])
            unpack(content, "snapshot.jsonl", [data])
            assert process.wait(timeout=10) == 0


if __name__ == "__main__":
    with ExitStack() as stack:
        root = Path(stack.enter_context(tempfile.TemporaryDirectory(prefix="ori-export-"))).resolve()
        exports = Exports(stack, str(Path(sys.argv[1]).resolve(strict=True)), root)
        fixture = exports.seed()
        exports.admission()
        exports.formats(*fixture)
        exports.archive()
        exports.files()
        exports.drain()
    print("Verified task downloads, evidence, extracted snapshot import and retry, refusals and shutdown.")
