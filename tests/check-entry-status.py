"""Exercise canonical entry status, exact ownership, visibility and field filtering over HTTP."""
from contextlib import ExitStack, closing
import json
import os
from pathlib import Path
import sqlite3
import sys
import tempfile

from support.paging import Chunks
from support.daemon import start_daemon as start
from support.harness import Mcp, invoke
with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
    root = Path(tmp).resolve()
    p = root / "project"
    p.mkdir()
    cli = start(stack, sys.argv[1], root / "home", os.environ)
    def call(*args):
        return invoke(cli, p, *args)
    def output(*args):
        return json.loads(call(*args, "--json"))
    def read(addr):
        return output("task", "show", addr)
    def change(addr, status, *args):
        return output("task", "update", addr, "--status", status, *args)
    call("project", "add")
    catalog = {t["name"]: t for t in Mcp(cli).send("tools/list", {})["tools"]}
    fields = catalog["task_show"]["outputSchema"]["properties"]
    for name in ["status", "next", "needs_input", "continuations", "acceptance", "position", "working_revision"]:
        assert name in fields, ("missing task_show field", name)
    for tool in ["search_query", "timeline"]:
        spec = catalog[tool]["inputSchema"]
        assert "task" not in spec.get("required", []) and "task" in spec["properties"], tool
    invalid = Mcp(cli).call("task_add", p, id="CHOICE-T-1", type="task",
                                  title="Example", desc="Invalid ID override", author={"kind":"agent","agent":"writer","session":"status"}, error="invalid_argument")
    assert "id" in invalid["message"], invalid
    def add(kind, title, desc, *extra):
        row = output("task","add","--type",kind,"--title",title,"--desc",desc,"--author","writer",
                     "--session","status",*extra)
        detail = read(row["id"])
        assert row["id"] == detail["id"] and row["revision"] == detail["revision"]
        assert row["status"] == "planned" and not detail["needs_input"]
        return row["id"]
    task = add("task", "Retry Sync", "Handle a disconnect")
    def stored(public_id):
        with closing(sqlite3.connect((p / ".ori/ledger.db").as_uri() + "?mode=ro", uri=True)) as db, db:
            data, = db.execute("SELECT data FROM work_nodes n JOIN task_ids i ON i.owner=n.id WHERE i.public_id=?", (public_id,)).fetchone()
            triggers = [r[0] for r in db.execute("SELECT name FROM sqlite_schema WHERE type='trigger'")]
        item = json.loads(data)
        assert "state" not in item and "body" not in item and "entry_legacy_status" not in triggers, (item,triggers)
        return item
    added = stored(task)
    assert (added["desc"], added["status"]) == ("Handle a disconnect","planned")
    assert all("state" not in row for row in output("project","status","--all")["priority_items"])
    branch = add("pull_request", "Release", "Retry procedure", "--parent", task)
    leaf = add("sub_task", "Review trace", "Check a disconnect", "--parent", branch)
    assert [e["id"] for e in output("task","list","--title","retry","--desc","disconnect")["items"]] == [task]
    change(leaf,"in-progress")
    call("task","add","--type","decision","--author","tester","--session","entry","--parent",leaf,"--title","Ship?", "--option","Hold","--option","Ship")
    call("task","add","--type","decision","--author","tester","--session","entry","--parent",task,"--title","Who decides?")
    assert len(output("task","decisions",branch,"--open")["items"]) == 1
    assert len(output("task","decisions",task,"--open")["items"]) == 2
    assert read(leaf)["needs_input"] and read(branch)["needs_input"]
    generation = output("project", "status")["generation"]
    errors = []
    for args in [("task","update",branch,"--status","closed"),("task","log",leaf,"Child write")]:
        try:
            call(*args)
        except AssertionError as err:
            errors.append(str(err))
    assert len(errors) == 2
    assert "conflict: an open decision" in errors[0], errors
    assert f"invalid_argument: logs belong to the top-level task {task}" in errors[1], errors
    assert output("project", "status")["generation"] == generation
    change(branch,"closed","--disposition","rejected","--reason","Not in this release")
    assert stored(branch)["status"] == "closed"
    assert read(leaf)["status"] == "in-progress"
    assert len(output("task","decisions","--open")["items"]) == 1
    assert len(output("task","list","--active")["items"]) == 2
    assert not read(branch)["needs_input"] and read(task)["needs_input"]
    closed_child = add("sub_task", "Archive evidence", "Record evidence", "--parent", branch)
    assert read(closed_child)["historical"]
    assert not output("task","list","--text","Review trace","--view","current")["items"]
    change(branch,"paused","--reason","Owner resumed review")
    assert read(branch)["desc"] == "Retry procedure"
    assert len(output("task","decisions",task,"--open")["items"]) == 2
    projection=p/f".ori/tasks/{task}/tasks.md"
    assert not projection.exists()
    output("task","update",branch,"--title","QA review","--desc","Review the current candidate")
    updated = stored(branch)
    assert (updated["desc"], updated["status"]) == ("Review the current candidate","paused")
    assert read(branch)["desc"] == updated["desc"]
    history = output("task","history",branch)["events"]
    assert "Not in this release" in json.dumps(history)
    with closing(sqlite3.connect(p/".ori/ledger.db")) as db, db:
        assert db.execute("select h.previous_status,h.new_status from entry_status_history h join work_nodes n on n.id=h.entry_id join task_ids i on i.owner=n.id where i.public_id=? order by h.id",(branch,)).fetchall() == [(None,"planned"),("planned","closed"),("closed","paused")]
    assert [e["new_status"] for e in output("task","history",branch,"--status","planned","--status","closed","--status","paused")["events"]] == ["paused","closed","planned"]
    for title,description in [("Pretry timer","chair"),("Retry timer","AI"),("Café", "A quoted ticket")]:
        add("task",title,description)
    assert [r["title"] for r in output("task","list","--title","retry","--desc","AI")["items"]] == ["Retry timer"]
    assert [r["title"] for r in output("task","list","--title","cafe","--desc",chr(34)+"quoted"+chr(34))["items"]] == ["Café"]
    print("CLI/HTTP canonical status, history, closed branch filtering/reopen, entry descriptions and log ownership passed.")

    mcp = Mcp(cli)
    parent = mcp.add_task(p, "Release", "Release")
    finding = mcp.add_task(p, "Checked", "Review", kind="defect", parent=parent)
    mcp.call("task_update", p, task=finding, status="blocked", author={"kind":"owner"})
    before = mcp.call("task_show", p, task=finding)
    assert before["status"] == "blocked" and "diagnostics" not in before
    archive = dict(task=parent, reason="Reviewed", archive_disposition="completed", author={"kind":"owner"})
    mcp.call("task_archive", p, error="conflict", **archive)
    assert not mcp.call("task_show", p, task=parent)["archived"]
    assert mcp.call("task_show", p, task=finding) == before
    mcp.call("task_update", p, task=finding, status="closed", finding_status="Closed",
             disposition="completed", evidence="Reviewed the blocking finding", author={"kind":"owner"})
    archive_reply = mcp.call("task_archive", p, **archive)
    assert archive_reply["archived"]
    print("Completed archive waits for unfinished findings.")

    owner = {"kind": "owner"}

    def history(task, **filters):
        return mcp.call("task_history", p, task=task, **filters)["events"]

    def complete(task, event, field):
        continuation, = (part for part in event["continuations"] if part["field"] == field)
        cursor = continuation["cursor"]
        text = event["description"] if field else ""
        progress = Chunks(continuation)
        while cursor:
            chunk = mcp.call("task_read", p, task=task, cursor=cursor)
            progress.accept(cursor, chunk)
            text += chunk["text"]
            cursor = chunk["next_cursor"]
        return text

    reason = "échéance " * 900
    for disposition in ("rejected", "completed", None):
        task = mcp.add_task(p, "Archive and restore", "")
        patch = {"disposition": disposition} if disposition else {}
        mcp.call("task_update", p, task=task, author=owner, status="closed", reason=reason, **patch)
        closed, = history(task, status=["closed"])
        assert closed.get("patch", {}) == patch and complete(task, closed, "/description") == reason
        mcp.call("task_archive", p, task=task, author=owner, archive_disposition="cancelled")
        archived = history(task)[0]
        assert archived["disposition"] == "cancelled" and archived.get("previous_disposition") == disposition
        restored = mcp.call("task_reopen", p, task=task, author=owner, reason="Resume")
        assert restored["status"] == "closed" and restored["disposition"] == disposition
        change(task, "planned", "--reason", reason)
        for filters in ({}, {"status": ["planned"]}):
            reopened = history(task, **filters)[0]
            assert reopened.get("previous_disposition") == disposition
            assert complete(task, reopened, "/description") == reason

    # Escaped control characters can push a bounded patch past the whole-event limit.
    large = "\x01" * 4096
    mcp.call("task_update", p, task=task, author=owner, status="closed", disposition="rejected",
             reason=large, desc=large, next=large)
    event = json.loads(complete(task, history(task)[0], ""))
    assert event["patch"]["disposition"] == "rejected" and event["description"] == large
    assert history(task, status=["closed"])[0]["patch"] == {"disposition": "rejected"}

    root = mcp.add_task(p, "Unanswered decision", "")
    question = mcp.add_task(p, "Proceed?", "", kind="decision", parent=root)
    mcp.call("task_update", p, task=root, author=owner, disposition="completed", error="invalid_argument")
    mcp.call("task_add", p, type="task", title="Open", disposition="rejected", author=owner, error="invalid_argument")
    change(root, "closed", "--disposition", "rejected")
    before = read(root), history(root)
    for patch in ({}, {"status": "closed"}):
        mcp.call("task_update", p, task=root, author=owner, disposition="completed", error="conflict", **patch)
        assert (read(root), history(root)) == before
    change(root, "planned")
    mcp.call("task_answer", p, task=question, answer="Proceed", author=owner)
    change(root, "closed", "--disposition", "rejected")
    update_reply = mcp.call("task_update", p, task=root, author=owner, disposition="completed")
    assert update_reply["disposition"] == "completed"

    root = mcp.add_task(p, "Branch", "")
    child = mcp.add_task(p, "Child", "", parent=root)
    leaf = mcp.add_task(p, "Leaf", "", parent=child)
    branch = [root, child, leaf]
    for task in branch:
        mcp.call("flow_start", p, task=task, author=owner)
        mcp.call("flow_close", p, task=task, author=owner, outcome="Finished")
    for kind, args in [("archive", {"archive_disposition": "cancelled"}), ("reopen", {})]:
        previous = {task: read(task)["revision"] for task in branch}
        mcp.call("task_" + kind, p, task=root, author=owner, reason="Review", **args)
        for task in branch:
            current = read(task)["revision"]
            kinds = [kind if task == root else "branch_" + kind]
            if kind == "reopen":
                kinds.insert(1 if task == root else 0, "flow_retired")
            assert [(e["type"], e["revision"]) for e in history(task)[:len(kinds)]] == [(k, current) for k in kinds]
            if task != root:
                conflict = mcp.call("task_update", p, task=task, author=owner, title="Changed",
                                    if_revision=previous[task], error="conflict")
                assert conflict["detail"] == {"current_revision": current, "changed_fields": ["archived"]}
    print("Disposition, status continuation, branch revision and descendant conflicts passed.")
