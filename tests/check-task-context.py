"""Exercise task context through the public CLI and MCP on a disposable ledger."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
import json
from pathlib import Path
import sys
import tempfile

from support.backup import backup
from support.harness import Mcp, connect, invoke
from support.paging import Chunks
from support.static_snapshot import entry, write


def read(api, project, task, part):
    progress = Chunks(part if "offset" in part else None)
    text = []
    cursor = part["cursor"]
    while cursor:
        chunk = api.call("task_read", project, task=task, cursor=cursor)
        progress.accept(cursor, chunk)
        text.append(chunk["text"])
        cursor = chunk["next_cursor"]
        assert chunk["eof"] == (cursor is None)
    return json.loads("".join(text))


def detail(api, project, preview):
    task = preview["task_id"]
    query = dict(task=task, event=[preview["type"]], limit=1)
    while True:
        page = api.call("timeline", project, **query)
        for row in page["items"]:
            if row["event_id"] == preview["event_id"]:
                return read(api, project, task, row) if row.get("truncated") else row
        assert page["next_cursor"], preview
        query["cursor"] = page["next_cursor"]


def compare_during_edits(cli, api, project):
    task = api.add_task(project, "r0", "Track edits", lens="r0")
    writer = Mcp(cli)
    with ThreadPoolExecutor(max_workers=1) as pool:
        for n in range(1, 17):
            label = f"r{n}"
            update = pool.submit(writer.call, "task_update", project, task=task, title=label,
                                 lens=label, author={"kind": "owner"})
            page = api.call("task_context", project, task=task)
            update.result()
            header = page["task"]
            review = page["evidence"][0]
            assert header["title"] in (f"r{n-1}", label)
            assert header["title"] == header["lens"] == review["lens"]
            assert header["revision"] == review["revision"]


def compare_history(api, project):
    owner = {"kind": "owner"}
    root = api.add_task(project, "Reviewed", "Audit trail", verdict="pass")
    for _ in range(2):
        api.call("task_update", project, task=root, author=owner, verdict=None)
    update, = api.call("timeline", project, task=root, event=["updated"])["items"]
    page = api.call("task_context", project, task=root, limit=1)
    latest, = page["evidence"]
    assert latest["event_id"] == update["event_id"] and latest.get("verdict") is None
    prior, = api.call("task_context", project, task=root, cursor=page["next_cursor"])["evidence"]
    assert prior["verdict"] == "pass"

    branch = api.add_task(project, "Retired", "Previous plan", parent=root, kind="sub_task")
    old = api.add_task(project, "Original?", "Old proposal", parent=branch, kind="decision", options=["Yes", "No"])
    api.call("task_update", project, task=branch, author=owner, status="closed", disposition="rejected")
    active = api.add_task(project, "New?", "Current proposal", parent=root, kind="decision", options=["Yes", "No"])
    visible, = api.call("task_decisions", project, task=root, state="open")["items"]
    page = api.call("task_context", project, task=root, limit=1)
    current, = page["decisions"]
    assert current["id"] == visible["id"] == active
    prior, = api.call("task_context", project, task=root, cursor=page["next_cursor"])["decisions"]
    assert prior["id"] == old
    listed = api.call("task_decisions", project, task=root, state="any")["items"]
    for decision in (current, prior):
        item = next(row for row in listed if row["id"] == decision["id"])
        for field in ("status", "resolution", "ancestor_historical", "archived"):
            assert decision[field] == item[field]


def check(binary, directory):
    home = directory / "home"
    project = directory / "project"
    project.mkdir()
    db = project / ".ori" / "ledger.db"
    root, task = "CTX-T-1", "CTX-S-2"
    requirements = ["First", "界🌏" * 1800, "First"]
    owner = {"kind": "owner"}
    with ExitStack() as stack:
        cli, api = connect(stack, binary, home)
        api.call("project_add", project, key="CTX")
        entries = [entry("root", "Project"), entry("child", "Review", type="sub_task",
                   parent="root", requirements=requirements, desc="Read the requirements")]
        invoke(cli, project, "project", "import", str(write(directory / "snapshot", entries)))

        def change(tool, subject, **args):
            return api.call(tool, project, task=subject, author=owner, **args)

        def context(**args):
            return api.call("task_context", project, task=task, **args)

        empty = context()
        absent = api.call("flow_status", project, task=task)
        assert empty["flow"]["state"] == absent["state"] == "absent"
        assert empty["flow"]["revision"] == absent["revision"]
        assert empty["task"]["parent"] == empty["task"]["root_id"] == root
        assert not empty["task"]["requirements"]
        part, = empty["task"]["continuations"]
        assert part["field"] == "/requirements" and part["offset"] == 0
        assert read(api, project, task, part) == requirements
        api.call("task_context", project, task="CTX-S-404", error="not_found")
        other = directory / "unregistered"
        other.mkdir()
        api.call("task_context", other, task=task, error="unregistered_project")

        change("flow_budget_adopt", root, used=2, cap=8)
        for subject in (root, task):
            change("flow_start", subject)
            change("flow_pass_reserve", subject, key=subject, assignment="Collect evidence")
        change("flow_await", task, wait_key="owner", reason="Awaiting owner input", next="flow handoff")
        question = api.add_task(project, "Which?", "Choose", kind="decision", parent=task, options=["A", "B"])
        change("task_answer", question, answer=2)
        blocker = api.add_task(project, "Prerequisite", "External work")
        change("task_link", blocker, targets=[task], relation="block")
        finding = api.add_task(project, "External issue", "Open", kind="defect", parent=blocker,
                               blocking=True, severity="high", affected=task)
        artifact = change("artifact_add", root, name="proof", filename="proof.txt", bytes_base64="YQ==")
        for _ in range(2):
            change("task_update", finding, artifact="proof", artifact_owner=root,
                   artifact_revision=artifact["revision"])
        pin, = api.call("task_context", project, task=finding)["evidence"]
        assert pin["artifact_name"] == detail(api, project, pin)["artifact"]["name"] == "proof"
        note, log = "λ🪶" * 12000, "root progress 🌿" * 12000
        change("task_note", task, text=note)
        change("task_log", root, text=log, artifact="proof", artifact_revision=artifact["revision"],
               evidence="Read the report", working_revision="abc")
        change("task_note", task, text="second note")
        change("task_update", task, status="blocked", reason="Waiting", next="task handoff",
               assignee="reviewer", acceptance="Verify", lens="style", verdict="blocked", revision_reviewed="abc")
        page = context()
        assert json.loads(invoke(cli, project, "task", "context", task, "--json")) == page
        assert page["next_cursor"] in invoke(cli, project, "task", "context", task)
        assert page["project"] == str(project)
        shown = api.call("task_show", project, task=task)
        for key in ("revision", "title", "status", "desc", "assignee", "acceptance", "next", "lens", "verdict"):
            assert page["task"][key] == shown[key]
        status = api.call("flow_status", project, task=task)
        for key in ("state", "revision", "since", "wait", "next", "budget", "budget_revision"):
            assert page["flow"][key] == status[key]
        assert page["flow"]["budget_root"] == root and page["flow"]["budget"]["open"] == 2
        local, = page["open_passes"]
        assert all(local[key] == value for key, value in status["open_passes"][0].items())
        assert page["blockers"][0]["link"] == api.call("task_links", project, task=task)["items"][0]
        assert page["findings"][0]["id"] == finding
        assert page["decisions"][0]["answer"] == api.call("task_show", project, task=question)["answer"]
        pinned = api.call("task_history", project, task=task, cursor=page["history_cursor"])
        assert pinned == api.call("task_history", project, task=task)
        context(cursor=page["history_cursor"], error="cursor_stale")
        api.call("task_history", project, task=task, cursor=page["next_cursor"], error="cursor_stale")
        api.call("task_context", project, task=root, cursor=page["next_cursor"], error="cursor_stale")
        tail = context(cursor=page["next_cursor"], limit=1)
        assert not tail["next_cursor"] and not tail["decisions"]
        status, recent, progress, earlier = page["evidence"] + tail["evidence"]
        assert status["type"] == detail(api, project, status)["type"] == "status"
        assert recent["text"] == "second note" and not recent["truncated"]
        assert progress["artifact_name"] == "proof" and progress["task_id"] == root
        for preview, text in [(progress, log), (earlier, note)]:
            assert preview["truncated"] and text.startswith(preview["text"])
            assert detail(api, project, preview)["text"] == text
        compare_history(api, project)
        compare_during_edits(cli, api, project)
        context(cursor=page["next_cursor"], error="cursor_stale")
        api.call("task_history", project, task=task, cursor=page["history_cursor"], error="cursor_stale")
        backup(db, directory / "backup.db")
        change("task_note", task, text="abandoned branch")
        fork = context(limit=1)
    backup(directory / "backup.db", db)
    with ExitStack() as stack:
        _, api = connect(stack, binary, home)
        change("task_note", task, text="other branch")
        assert context()["generation"] == fork["generation"]
        context(cursor=fork["next_cursor"], error="cursor_stale")
        api.call("task_history", project, task=task, cursor=fork["history_cursor"], error="cursor_stale")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-context-") as tmp:
        check(str(Path(sys.argv[1]).resolve()), Path(tmp).resolve())
