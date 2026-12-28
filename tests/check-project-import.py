#!/usr/bin/env python3
"""Exercise static project snapshots via the packaged CLI and private daemons."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, closing
from hashlib import sha256
import json
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
import sys
import tempfile
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from ori_api.ori.api.ActivityService_Client import ActivityServiceClient
from ori_api.ori.api.FlowService_Client import FlowServiceClient
from ori_api.ori.api.activityservice.timeline.In import In as Timeline
from ori_api.ori.api.flowservice.flowstatus.In import In as FlowStatus
from support.backup import backup
from support.daemon import start_daemon
from support.rpc import client
from support.static_snapshot import entry, write

from support.harness import Mcp, invoke
owner = {"kind": "owner"}
first = "2026-04-01T00:00:00.000000001Z"
last = "2026-04-01T00:00:00.000000002Z"
offset = "2026-04-01T03:00:00.000000002+03:00"
answer = dict(value=2, author=owner, reason="Approved", recorded_at=offset)
closed = dict(status="closed", recorded_at=last, author=owner)
archive = entry("root", "Archived", status="closed", archived=True, disposition="cancelled")
child = entry("child", "Unfinished", parent="root", type="sub_task")


def question(local, **args):
    return entry(local, local, type="decision", status="closed", parent="root",
                 decision=dict(options=["No", "Yes"], answer=answer), **args)


def attempt(cli, project, *args):
    return subprocess.run([*cli, "project", "import", *args], cwd=project, text=True,
                          capture_output=True, timeout=15)


def reject(cli, project, *args):
    result = attempt(cli, project, *args)
    assert result.returncode and result.stderr, (args, result)
    return result.stderr


def snapshot_formats(help_text, guide):
    """The snapshot format of `--help` and of docs/storage.md, without their headings and the guide's text fences."""
    usage, help_body = help_text.split("\n\n", 1)
    assert usage.startswith("Usage: ori project import"), usage
    section = guide.split("## Import a static project snapshot\n\n", 1)[1].split("\n## ", 1)[0]
    guide_lines, fenced = [], False
    for line in section.split("\n\n", 1)[1].splitlines():
        if line == "```text":
            fenced = True
        elif fenced and line == "```":
            fenced = False
        else:
            guide_lines.append(line)
    return help_body.strip(), "\n".join(guide_lines).strip()


def examples(cli, root):
    help_text = invoke(cli, root, "project", "import", "--help")
    guide = (Path(__file__).resolve().parents[1] / "docs/storage.md").read_text()
    in_help, in_guide = snapshot_formats(help_text, guide)
    assert in_help == in_guide, "docs/storage.md and src/project-import.md describe different snapshot formats"
    for index, text in enumerate((help_text, guide)):
        project = root / str(index) / "example"
        project.mkdir(parents=True)
        body = text.split("```bash\nset -eo pipefail\n", 1)[1].split("```", 1)[0]
        script = 'set -eo pipefail\nori() { "$BIN" --port "$PORT" "$@"; }\n' + body
        run = subprocess.run(["bash", "-c", script], cwd=project, capture_output=True, text=True,
                             env=dict(os.environ, BIN=cli[0], PORT=cli[2]), timeout=15)
        assert not run.returncode and "Report received" in run.stdout, (run.stdout, run.stderr)


def clients(cli, project, snapshot):
    api = Mcp(cli)
    assert not any("import" in t["name"] for t in api.send("tools/list", {})["tools"])
    api.call("project_import", project, snapshot=str(snapshot), error="not_found")
    url = "http://127.0.0.1:" + cli[2]
    with urlopen(url + "/admin/api/commands", timeout=5) as res:
        assert b"project_import" not in res.read()
    payload = json.dumps(dict(project=str(project), snapshot=str(snapshot))).encode()
    for path, origin, code in [
        ("/api/ProjectService/projectImport", url, 404),
        ("/cli/project/import", url, 403),
        ("/cli/project/import", "https://example.com", 403),
    ]:
        req = Request(url + path, data=payload, headers={"Content-Type": "application/json", "Origin": origin})
        try:
            urlopen(req, timeout=5).close()
        except HTTPError as error:
            assert error.code == code, (path, error.code, error.read())
        else:
            raise AssertionError(path)


def invalid(cli, project):
    task = entry("root", "Work")
    data = project / "bad"
    for records in [
        [dict(task, status="closed"), entry("q","Unanswered",type="decision",parent="root",decision={"options":[]})],
        [], [task, task], [dict(task, extra=3)], [child, task], [task, dict(child, archived=False)],
        [dict(archive, disposition="completed"), child], [dict(archive, status="planned")],
        [archive, dict(record="flow", owner="root", state="running")],
        [task, dict(record="budget", owner="root", initial=0, used=2)],
        [task, dict(record="log", author=owner, owner="root", text="bad", artifact="missing")],
        [task, dict(record="log", author=owner, owner="root", text="bad", recorded_at="2026-02-30")],
        [task, dict(record="log", author=owner, owner="root", text="bad", recorded_at=last.replace("2Z", "23Z"))],
        [dict(task, history=[closed])],
        [task, question("q", history=[closed, closed])],
        *([task, question("q", history=[dict(closed, **fields)])] for fields in [
            dict(reason="Denied"), dict(recorded_at=first),
            dict(author=dict(kind="agent", agent="bot", session="s")),
        ]),
    ]:
        write(data, records)
        reject(cli, project, data)
    manifest = data / "snapshot.jsonl"
    for bad in ['{"version":0}', '{"version":1}\n\n', '{"version":1,"version":1}',
                '{"version":1}\n{"record":"entry","author":{"kind":"owner"},"id":"a","id":"b","type":"task","title":"T","status":"planned"}']:
        manifest.write_text(bad)
        error = reject(cli, project, data)
        assert "line" in error
    manifest.write_text("# Tasks\n")
    reject(cli, project, manifest)
    reject(cli, project, data)
    reject(cli, project, project / ".ori")
    reject(cli, project, project / ".ori/ledger.db")
    files = data / "files"
    files.mkdir()
    proof = files / "data"
    proof.write_bytes(b"abc")
    write(data, [task], [(proof, "data", "missing")])
    error = reject(cli, project, data)
    assert "artifact.owner" in error
    managed = project / ".ori/storage" / sha256(b"abc").hexdigest() / "data"
    assert not managed.exists(), managed
    write(data, [task], [(proof, "data", "root")])
    source = manifest.read_text()
    for bad in ["../data", "/absolute", "files/../data", "files/missing"]:
        manifest.write_text(source.replace("files/data", bad))
        reject(cli, project, data)
    manifest.write_text(source)
    proof.write_bytes(b"bad")
    error = reject(cli, project, data)
    assert error.startswith("invalid_argument:")
    proof.write_bytes(b"abc")
    managed.parent.mkdir(exist_ok=True)
    managed.write_bytes(b"bad")
    error = reject(cli, project, data)
    assert error.startswith("integrity_error:")
    assert managed.read_bytes() == b"bad"
    managed.write_bytes(proof.read_bytes())
    control = project.parent / "valid"
    control.mkdir()
    invoke(cli, control, "project", "add")
    invoke(cli, control, "project", "import", data)

    def invalid_entry(reason):
        error = reject(cli, project, data)
        assert error.startswith("invalid_argument:") and reason in error, error
        with closing(sqlite3.connect(project / ".ori/ledger.db")) as db:
            assert db.execute("SELECT generation FROM project_state").fetchone() == (1,)
            assert db.execute("SELECT count(*) FROM work_nodes").fetchone() == (0,)
        assert managed.read_bytes() == b"abc"
        link.unlink()

    link = files / "link"
    link.symlink_to(proof)
    invalid_entry("unexpected snapshot entry files/link")
    link.hardlink_to(proof)
    invalid_entry("hard-linked input files/")
    link.write_bytes(b"extra")
    invalid_entry("unlisted files in snapshot")


def validate_fields(cli, root):
    project = root / "fields"
    project.mkdir()
    invoke(cli, project, "project", "add", "--key", "SC")
    source = project / "snapshot"
    task = entry("root", "Example")
    flow = dict(record="flow", owner="root", state="running")
    deadline = "2038-01-01T00:00:00Z"
    budget = dict(record="budget", owner="root", initial=0, used=0, cap=3, deadline=deadline)
    finding = entry("d", "Finding", type="defect")
    missing = task.copy()
    del missing["author"]
    conflict = question("q", history=[dict(closed, author=dict(kind="agent", agent="bot", session="s"))])
    del conflict["parent"]
    failures = []
    for number, (rows, line, field) in enumerate([
        ([missing], 2, "author"),
        ([dict(task, author=None)], 2, "expected an author object"),
        ([dict(task, author="owner")], 2, "expected an author object"),
        ([task, dict(record="note", owner="root", text="note", recorded_at=first)], 3, "author"),
        ([task, dict(record="log", owner="root", text="log")], 3, "author"),
        ([dict(task, history=[dict(status="planned", recorded_at=first)])], 2, "author"),
        ([dict(record="artifact", id="a", name="data", path="files/data", size=0,
               sha256=sha256(b"").hexdigest())], 2, "author"),
        *(([dict(task, author=dict(kind="agent", agent=name, session=session))], 2,
           "agent and session must both be nonblank") for name, session in [(" ", "s"), ("bot", " ")]),
        ([conflict], 2, "conflicts with answer"),
        ([dict(task, author=dict(kind="owner", extra=True))], 2, "extra"),
        ([dict(finding, finding=dict(kind="defect", severity="bad"))], 2, "severity"),
        ([dict(finding, finding=dict(kind="defect", status="bad"))], 2, "status"),
        ([dict(archive, disposition="completed"), child], 3, "status"),
        ([dict(child, parent="gone")], 2, "parent"),
        ([task, flow, flow], 4, "duplicate flow owner"),
        ([task, dict(budget, deadline=last)], 3, "deadline"),
        *(([task, dict(budget, deadline=deadline[:index] + "+" + deadline[index + 1:])], 3, "deadline")
        for index in (0, 5, 8, 11, 14, 17)),
        ([task, dict(record="log", author=owner, owner="gone", text="log")], 3, "log.owner"),
        ([task, dict(record="note", author=owner, owner="gone", text="note", recorded_at=first)], 3, "note.owner"),
        ([task, dict(flow, owner="gone")], 3, "flow.owner"),
        ([task, dict(budget, owner="gone")], 3, "budget.owner"),
        ([task, dict(record="pass", owner="gone", round=1, key="k", assignment="a")], 3, "pass.owner"),
        ([task, dict(record="log", author=owner, owner="root", text="log", artifact="gone")], 3, "log.artifact"),
        ([task, dict(finding, finding=dict(kind="defect", affected="gone"))], 3, "finding.affected"),
        ([task, dict(finding, finding=dict(kind="defect", artifact="gone"))], 3, "finding.artifact"),
        ([task, dict(budget, used=1)], 3, "used"),
    ]):
        target = root / f"invalid-{number}"
        target.mkdir()
        invoke(cli, target, "project", "add")
        if rows[0]["record"] == "artifact":
            proof = target / "snapshot/files/data"
            proof.parent.mkdir(parents=True)
            proof.touch()
            source_dir = proof.parent.parent
        else:
            source_dir = source
        result = attempt(cli, target, write(source_dir, rows))
        if not (result.returncode and f"line {line}" in result.stderr and field in result.stderr):
            failures.append((line, field, result.stderr, result.stdout))
    assert not failures, failures
    questions = []
    for label, history in [("absent", []), ("initial", [closed]),
                           ("multi", [dict(status="planned", recorded_at=first, author=owner), closed])]:
        row = question(label, **({"history": history} if history else {}))
        row["decision"] = dict(options=[], answer=dict(value="Approved", author=owner, recorded_at=last))
        questions.append(row)
    invoke(cli, project, "project", "import", write(source, [task, budget, flow, *questions]))
    api = Mcp(cli)
    result = api.call("flow_budget_adopt", project, author={"kind":"owner"}, task="SC-T-1", used=0, cap=3, deadline=deadline)
    assert result["deadline"] == deadline
    imported_flow_history(cli, project, api)
    for number in (2, 3, 4):
        task_id = f"SC-Q-{number}"
        history = api.call("task_history", project, task=task_id, status=["closed"])["events"]
        assert len(history) == 1 and history[0].get("description") is None, history
        assert history[0].get("previous_status") == ("planned" if number == 4 else None)


def imported_flow_history(cli, project, api):
    origin = "http://127.0.0.1:" + cli[2]
    task = "SC-T-1"
    flows = client(origin, FlowServiceClient)
    status = FlowStatus(project=str(project), task=task)
    api.call("flow_pass_reserve", project, task=task, key="check", assignment="Verify", author=owner)
    active, = flows.flowStatus_json(status).flow.openPasses
    assert active.key == "check"
    api.call("flow_pause", project, task=task, author=owner)
    api.call("flow_pass_finish", project, task=task, key="check", outcome="Verified", author=owner)
    api.call("flow_resume", project, task=task, author=owner)
    assert flows.flowStatus(status).flow.openPasses == []
    api.call("flow_close", project, task=task, outcome="Done", author=owner)

    activity = client(origin, ActivityServiceClient)
    query = Timeline(project=str(project), task=task, groups=None, event=["flow_pause", "flow_resume", "flow_close"],
                     all=None, cursor=None, descendants=None, limit=None, since=None, until=None)
    for read in (activity.timeline_json, activity.timeline):
        closed, resumed, paused = read(query).items
        assert paused.payload.previous.state == "running"
        assert paused.payload.previous.openPasses is None
        assert resumed.payload.previous.openPasses == [active]
        assert closed.payload.previous.openPasses == []


def state(api, project):
    def call(op, **args):
        return api.call(op, project, **args)
    root = "QA-T-1"
    assert not call("task_list", view="current")["items"]
    assert len(call("task_list", view="archived")["items"]) == 5
    decisions = call("task_decisions", task=root, state="answered")["items"]
    assert len(decisions) == 3, decisions
    for d in decisions:
        args = dict(task=d["id"])
        assert call("task_show", **args)["answer"] == "Yes"
        history = call("task_history", **args, status=["closed"])["events"]
        assert len(history) == 1 and history[0]["recorded_at"] == last, history
        assert history[0]["description"] == answer["reason"], history
        events = call("timeline", **args)["items"]
        answers = [e for e in events if e["type"] == "task_answer"]
        assert len(answers) == 1 and answers[0]["recorded_at"] == last, events
        assert answers[0]["author"] == owner and answers[0]["answer"] == "Yes"
        prior = "planned" if d["title"] == "multi" else None
        assert history[0].get("previous_status") == prior, history
        assert answers[0].get("previous_status") == prior, answers
        assert not any(e["type"] == "status" and e.get("new_status") == "closed" for e in events)
    note = next(e for e in call("task_history", task=root)["events"] if e["type"] == "note")
    assert note["author"] == owner and note["note"] == {"text": "Review"}, note
    assert call("task_show", task=root)["notes"] == [dict(text="Review", author=owner)]
    projected = call("timeline", task=root, event=["note"])["items"][0]
    assert projected["author"] == owner and projected["text"] == "Review" and "note" not in projected
    logs = call("timeline", task=root, event=["log"])["items"]
    assert [r["text"] for r in logs] == ["last", "first", "day", "unknown"], logs
    assert [r["text"] for r in call("timeline", event=["log"], since=first, until=offset)["items"]] == ["first"]
    assert [r["text"] for r in call("timeline", event=["log"], since=last)["items"]] == ["last"]
    call("task_reopen", task=root, reason="Inspect", next="Resume", author=owner)
    assert call("task_show", task=root)["status"] == "closed"
    assert len(call("task_list")["items"]) == 5
    assert len(call("task_decisions", task=root, state="answered")["items"]) == 3
    raw = "<!-- loop-state:begin -->\nuntouched\n<!-- loop-state:end -->"
    call("task_update", task=root, desc=raw, author=owner)
    assert call("task_show", task=root)["desc"] == raw


def check(binary, root):
    project = root / "review"
    project.mkdir()
    home = root / "home"
    rows = [archive, child, question("none"), question("initial", history=[closed]),
            question("multi", history=[dict(status="planned", recorded_at=first, author=owner), closed])]
    for text, instant in [("day", "2026-04-01"), ("last", offset), ("first", first), ("unknown", None)]:
        rows.append(dict(record="log", author=owner, owner="root", text=text, **({"recorded_at": instant} if instant else {})))
    rows.append(dict(record="note", author=owner, owner="root", text="Review", recorded_at=first))
    proof = root / "snapshot/files/data"
    proof.parent.mkdir(parents=True)
    proof.write_bytes(b"proof")
    snapshot = write(root / "snapshot", rows, [(proof, "data", None)])
    with ExitStack() as stack:
        cli = start_daemon(stack, binary, home, os.environ)
        examples(cli, root)
        validate_fields(cli, root)
        reject(cli, project, snapshot)
        invoke(cli, project, "project", "add", "--key", "QA")
        wrong = start_daemon(stack, binary, root / "other", os.environ)
        reject(wrong, project, snapshot)
        clients(cli, project, snapshot)
        invalid(cli, project)
        race = root / "race"
        race.mkdir()
        invoke(cli, race, "project", "add")
        inputs = [write(root / label, [entry(label, label)]) for label in ("one", "two")]
        with ThreadPoolExecutor(2) as pool:
            attempts = list(pool.map(lambda path: attempt(cli, race, path), inputs))
        assert sum(not r.returncode for r in attempts) == 1, attempts
        winner = inputs[next(i for i, r in enumerate(attempts) if not r.returncode)]
        items = Mcp(cli).call("task_list", race)["items"]
        assert [item["title"] for item in items] == [winner.name]
        args = ("project", "import", "snapshot", "--project", "review", "--json")
        dbfile = project / ".ori/ledger.db"
        before = dbfile.stat().st_ino
        with ThreadPoolExecutor(2) as pool:
            results = list(pool.map(lambda _: json.loads(invoke(cli, root, *args)), range(2)))
        assert results[0] == results[1] == dict(project=str(project), entries=5, artifacts=1,
                                               sha256=sha256((snapshot / "snapshot.jsonl").read_bytes()).hexdigest())
        assert dbfile.stat().st_ino == before
        with closing(sqlite3.connect(dbfile)) as db:
            assert db.execute("SELECT generation FROM project_state").fetchone() == (2,)
            for table in ("work_events", "project_events"):
                total, invalid_count = db.execute(
                    f"SELECT count(*), sum(coalesce(json_extract(event,'$.author.kind'),'') "
                    f"NOT IN ('owner','agent')) FROM {table}"
                ).fetchone()
                assert total and invalid_count == 0, (table, total, invalid_count)
        state(Mcp(cli), project)
    with ExitStack() as stack:
        cli = start_daemon(stack, binary, home, os.environ)
        replayed = json.loads(invoke(cli, root, *args))
        assert replayed == results[0]
        restored = root / "restored"
        (restored / ".ori").mkdir(parents=True)
        backup(dbfile, restored / ".ori/ledger.db")
        shutil.copytree(project / ".ori/storage", restored / ".ori/storage")
        invoke(cli, restored, "project", "add")
        receipt = json.loads(invoke(cli, restored, "project", "import", snapshot, "--json"))
        assert receipt == dict(results[0], project=str(restored)), receipt
        reject(cli, project, write(root / "other-snapshot", [entry("new", "Replace")]))
        assert len(Mcp(cli).call("task_list", project)["items"]) == 5


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-snapshot-") as tmp:
        check(str(Path(sys.argv[1]).resolve(strict=True)), Path(tmp).resolve())
    print("Verified static snapshot import, CLI scope, archived answers, exact log times and retries.")
