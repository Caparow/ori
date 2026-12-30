"""Check author, revision and log identity invariants at public entry points."""
from concurrent.futures import ThreadPoolExecutor
from base64 import b64encode
from hashlib import sha256
from contextlib import ExitStack, closing
import json
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
from support.rpc import post

from support.harness import connect, Mcp, invoke
owner = {"kind": "owner"}
maximum = (1 << 63) - 1


def raw(mcp, tool, project, **args):
    reply = mcp.send("tools/call", {"name": tool, "arguments": {"project": str(project), **args}})
    return reply["structuredContent"]


def contracts(cli, mcp, project):
    catalog = mcp.send("tools/list", {})["tools"]
    tools = {t["name"]: t["inputSchema"] for t in catalog}
    mutations = {t["name"] for t in catalog if not t["annotations"]["readOnlyHint"]}
    unattributed = {"project_add", "project_remove", "artifact_upload_begin", "artifact_upload_chunk"}
    writes = {name for name, schema in tools.items() if "author" in schema["properties"]}
    assert mutations == writes | unattributed and writes.isdisjoint(unattributed), (mutations - writes, writes - mutations)
    for name in sorted(writes):
        schema = tools[name]
        args = {}
        for key in schema["required"]:
            if key in ("project", "author"):
                continue
            field = schema["properties"][key]
            if key == "items":
                args[key] = [{k: 1 if k == "if_revision" else "probe" for k in field["items"]["required"]}]
                continue
            args[key] = (field["enum"][0] if "enum" in field else
                         ["target"] if field.get("type") == "array" else
                         1 if field.get("type") == "integer" else "probe")
        if name == "artifact_add":
            args.update(name="example", bytes_base64="YQ==")
        if name == "task_update_bulk":
            args.update(assignee=None)
        for actor in ({}, {"author": {"kind": "agent", "agent": "probe"}}):
            result = raw(mcp, name, project, **args, **actor)
            assert result.get("code") == "invalid_argument" and "author" in result["message"], (name, result)
        assert "author" in schema["required"], name
    task = mcp.add_task(project, "CLI", "")
    update = [*cli, "task", "update", task, "--title", "Changed"]
    for flags, error in ((["--author", "A"], "supply both"), (["--session", "s"], "supply both"),
                         (["--owner", "--author", "A", "--session", "s"], "use --owner or --author")):
        bad = subprocess.run([*update, *flags], cwd=project, capture_output=True, text=True, timeout=15)
        assert bad.returncode and error in bad.stderr, bad
    assert mcp.call("task_show", project, task=task)["title"] == "CLI"
    invoke(cli, project, "task", "update", task, "--title", "Owner edit")
    assert mcp.call("task_history", project, task=task)["events"][0]["author"] == owner


def bounds(cli, mcp, project):
    origin = f"http://127.0.0.1:{cli[2]}"
    task = mcp.add_task(project, "Checked", "")
    change = dict(task=task, title="Rejected", author=owner)
    initial = mcp.call("task_show", project, task=task)
    for value in (maximum + 1, -1, 0.5, None):
        result = raw(mcp, "task_update", project, if_revision=value, **change)
        assert result.get("code") == "invalid_argument", (value, result)
        status, refusal = post(origin, "TaskService/taskUpdate",
                               dict(project=str(project), ifRevision=False if value is None else value, **change))
        assert status == 400 and refusal["code"] == "invalid_argument" and refusal["fix"], refusal
        if value == -1:
            assert refusal == {**result, "detail": None, "cause": None}
        elif value is None:
            assert "expected a number or string, got boolean" in refusal["message"], refusal
        else:
            assert "i64" in refusal["message"], refusal
        bad = subprocess.run([*cli, "task", "update", task, "--title", "Rejected",
                              f"--if-revision={value}"], cwd=project, capture_output=True, timeout=15)
        why = b"if_revision must be in" if value == maximum + 1 else b"--if-revision expects a nonnegative integer"
        assert bad.returncode and why in bad.stderr, bad
    update_reply = raw(mcp, "task_update", project, if_revision=maximum, **change)
    assert update_reply["code"] == "conflict"
    assert mcp.call("task_show", project, task=task) == initial
    # Baboon encodes an omitted optional field as null.
    status, updated = post(origin, "TaskService/taskUpdate",
                           dict(project=str(project), task=task, title="No guard", ifRevision=None, author=owner))
    assert status == 200 and int(updated["task"]["revision"]) > initial["revision"]
    assert mcp.call("task_show", project, task=task)["title"] == "No guard"


def pins(cli, mcp, project):
    task = mcp.add_task(project, "Pins", "")
    guard = {}
    for data in ("YQ==", "Yg=="):
        result = mcp.call("artifact_add", project, task=task, name="proof", filename="proof", bytes_base64=data, author=owner, **guard)
        guard = {"if_revision": result["revision"]}
    def state():
        base = project / ".ori"
        files = {p.relative_to(base): p.read_bytes() for p in base.rglob("*")
                 if p.is_file() and not p.name.startswith("ledger.db")}
        with closing(sqlite3.connect(base / "ledger.db")) as db:
            tables = ("work_nodes", "work_events", "task_log_messages", "artifact_uploads", "native_receipts",
                      "artifact_versions", "artifact_names", "native_clock", "work_budgets")
            return files, {t: db.execute(f"SELECT * FROM {t} ORDER BY rowid").fetchall() for t in tables}
    before = state()
    failures = []
    for name, args in (
        ("artifact_show", dict(task=task, name="proof", revision=maximum + 1)),
        ("artifact_read", dict(task=task, name="proof", revision=maximum + 1)),
        ("task_log", dict(task=task, text="Do not append", artifact="proof", artifact_revision=maximum + 1, author=owner)),
        ("artifact_upload_begin", dict(name="upload", size=maximum + 1)),
        ("artifact_upload_chunk", dict(upload="missing", offset=maximum + 1, sha256="x", bytes_base64="YQ==")),
        ("artifact_read", dict(task=task, name="proof", offset=maximum + 1)),
        ("flow_budget_adopt", dict(task=task, used=maximum + 1, author=owner)),
        ("artifact_upload_begin", dict(task=task, name="proof", if_revision=maximum + 1)),
        ("flow_budget_adopt", dict(task=task, used=0, cap=maximum + 1, author=owner)),
        ("task_delete", dict(items=[dict(task=task, if_revision=maximum + 1)], author=owner)),
        ("artifact_delete", dict(items=[dict(task=task, name="proof", if_revision=maximum + 1)], author=owner)),
    ):
        result = raw(mcp, name, project, **args)
        if result.get("code") != "invalid_argument":
            failures.append((name, result.get("code", "accepted")))
    assert not failures and state() == before, (failures, before, state())
    upload = mcp.call("artifact_upload_begin", project, name="chunks")["upload"]
    def send(data, error=None):
        return mcp.call("artifact_upload_chunk", project, upload=upload, offset=0,
                        sha256=sha256(data).hexdigest(), bytes_base64=b64encode(data).decode(), error=error)
    send(bytes(262145), "invalid_argument")
    send(b"", "integrity_error")
    ack = send(b"abc")
    send(b"abd", "conflict")
    retry = send(b"abc")
    assert ack["next_offset"] == 3 and retry == ack
    assert mcp.call("artifact_upload_status", project, upload=upload)["next_offset"] == 3


def revisions(cli, mcp, project):
    task = mcp.add_task(project, "Log", "")
    rev = mcp.call("task_show", project, task=task)["revision"]
    def append(_):
        client = Mcp(cli)
        return client.call("task_log", project, task=task, text="Progress", author=owner,
                           request_key="simultaneous", if_revision=rev)
    with ThreadPoolExecutor(max_workers=2) as pool:
        log, retry = pool.map(append, range(2))
    assert log == retry
    row, = mcp.call("timeline", project, task=task, event=["log"])["items"]
    current = mcp.call("task_show", project, task=task)["revision"]
    stale = mcp.call("task_update", project, task=task, title="stale", author=owner,
                     if_revision=rev, error="conflict")
    assert current == log["revision"] == log["event"]["revision"] > rev, (rev, log, stale)
    assert stale["detail"] == {"current_revision": current, "changed_fields": ["log"]}, stale
    assert log["event_id"] == row["event_id"] and "id" not in log and "log_receipt" not in log and log["task_id"] == task


def replay(cli, mcp, project):
    dest = project.parent / "dest"
    dest.mkdir()
    mcp.call("project_add", dest, key="DST")
    task = mcp.add_task(project, "Original", "")
    args = dict(task=task, text="Original text", author=owner, request_key="original")
    original = mcp.call("task_log", project, **args)
    mcp.call("task_update", project, task=task, title="Edited", author=owner)
    log_reply = mcp.call("task_log", project, **args)
    assert log_reply == original
    moved = mcp.call("task_move", project, task=task, to_project=str(dest), root=True, author=owner)
    absent = raw(mcp, "task_log", project, **args)
    other = mcp.add_task(project, "Unrelated", "")
    mcp.call("task_log", project, task=other, text="Unrelated bytes", author=owner)
    reused = raw(mcp, "task_log", project, **args)
    assert absent.get("code") == reused.get("code") == "conflict", (absent, reused)
    assert "Unrelated bytes" not in json.dumps(reused)
    return args, dest, moved["mapping"][0]["destination_id"]


def run(binary, case, root):
    project = root / "project"
    project.mkdir()
    with ExitStack() as stack:
        cli, mcp = connect(stack, binary, root / "home")
        mcp.call("project_add", project, key="SRC")
        moved = case(cli, mcp, project)
    if moved:
        args, dest, imported = moved
        with ExitStack() as stack:
            _, mcp = connect(stack, binary, root / "home")
            mcp.call("task_log", project, **args, error="conflict")
            mcp.call("task_move", dest, task=imported, to_project=str(project), root=True, author=owner)
            mcp.call("task_log", project, **args, error="conflict")
            rows = mcp.call("timeline", project, event=["log"])["items"]
            assert sorted(r["text"] for r in rows) == ["Original text", "Unrelated bytes"]


if __name__ == "__main__":
    for case in (contracts, bounds, pins, revisions, replay):
        if len(sys.argv) == 2 or sys.argv[2] == case.__name__:
            with tempfile.TemporaryDirectory() as tmp:
                run(str(Path(sys.argv[1]).resolve()), case, Path(tmp).resolve())
            print(case.__name__, "passed")
