"""Exercise canonical entry status, exact ownership, visibility and field filtering over HTTP."""
from contextlib import ExitStack
import json
import os
from pathlib import Path
import runpy
import sqlite3
import subprocess
import sys
import tempfile

h = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
with tempfile.TemporaryDirectory() as tmp, ExitStack() as stack:
    root = Path(tmp).resolve()
    p = root / "project"
    p.mkdir()
    cli = h["start"](stack, sys.argv[1], root / "home", os.environ)
    def call(*args):
        return h["invoke"](cli, p, *args)
    def output(*args):
        return json.loads(call(*args, "--json"))
    def read(addr):
        return output("task", "show", addr)
    def change(addr, status, *args):
        return output("task", "update", addr, "--status", status, *args)
    call("project", "add")
    catalog = {t["name"]: t for t in h["Mcp"](cli).send("tools/list", {})["tools"]}
    fields = catalog["task_show"]["outputSchema"]["properties"]
    for name in ["status", "next", "needs_input", "continuations", "acceptance", "position", "working_revision"]:
        assert name in fields, ("missing task_show field", name)
    for tool in ["search_query", "timeline"]:
        spec = catalog[tool]["inputSchema"]
        assert "task" not in spec.get("required", []) and "task" in spec["properties"], tool
    invalid = h["Mcp"](cli).call("task_add", p, id="CHOICE-T-1", type="task",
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
        with sqlite3.connect((p / ".ori/ledger.db").as_uri() + "?mode=ro", uri=True) as db:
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
    errors = []
    for args in [("task","update",branch,"--status","closed"),("task","log",leaf,"Child write")]:
        try:
            call(*args)
        except AssertionError as err:
            errors.append(str(err))
    assert len(errors) == 2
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
    with sqlite3.connect(p/".ori/ledger.db") as db:
        assert db.execute("select h.previous_status,h.new_status from entry_status_history h join work_nodes n on n.id=h.entry_id join task_ids i on i.owner=n.id where i.public_id=? order by h.id",(branch,)).fetchall() == [(None,"planned"),("planned","closed"),("closed","paused")]
    assert [e["new_status"] for e in output("task","history",branch,"--status","planned","--status","closed","--status","paused")["events"]] == ["paused","closed","planned"]
    for addr,title,description in [("TEST-02","Pretry timer","chair"),("TEST-03","Retry timer","AI"),("TEST-04","Café", "A quoted ticket")]:
        add("task",title,description)
    assert [r["title"] for r in output("task","list","--title","retry","--desc","AI")["items"]] == ["Retry timer"]
    assert [r["title"] for r in output("task","list","--title","cafe","--desc",chr(34)+"quoted"+chr(34))["items"]] == ["Café"]
    print("CLI/HTTP canonical status, history, closed branch filtering/reopen, entry descriptions and log ownership passed.")

    mcp = h["Mcp"](cli)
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
    assert mcp.call("task_archive", p, **archive)["archived"]
    print("Completed archive waits for unfinished findings.")
