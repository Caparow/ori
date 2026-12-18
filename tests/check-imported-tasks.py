"""Verify Markdown originals, immutable task artifacts, native edits and backup restore."""
import argparse
import base64
from contextlib import ExitStack, closing
import os
from pathlib import Path
from support.static_snapshot import entry, write
import runpy
import shutil
import sqlite3
import tempfile

support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
rules = ["Match Äß", "Repeat", "Repeat", "Keep markup <!-- X -->\n- [x] D99"]


def daemon(stack, binary, home):
    cli = support["start"](stack, binary, home, os.environ)
    return cli, support["Mcp"](cli)


def check(binary, directory, layout):
    project = directory / "project"
    project.mkdir()
    ledger = project / ".ori"
    source = (project if layout == "nested" else directory) / "snapshot"
    owner = source / "files"
    owner.mkdir(parents=True)
    notes = owner / "plan-01.md"
    notes.write_text("Keep the authored plan.\n")
    resume = "# Original evidence\n\nUnstructured owner annotation.\n"
    (owner / "tasks.md").write_text(resume)
    write(source, [entry("release", "Imported task", desc="Original objective"),
                   entry("check", "Check result", type="milestone", parent="release"),
                   entry("bug", "Investigation", type="defect", finding=dict(kind="defect", severity="high", blocking=True)),
                   entry("wait", "Imported wait", status="blocked"),
                   dict(record="log", author={"kind": "owner"}, owner="release", text="Imported note", recorded_at="2025-04-03")],
          [(owner / "tasks.md", "tasks.md", "release"), (notes, notes.name, "release")])
    outside = project / "outside.txt"
    outside.write_text("External evidence\n")
    originals = {p.relative_to(source): p.read_bytes() for p in source.rglob("*") if p.is_file()}
    home = directory / "home"
    with ExitStack() as stack:
        cli, api = daemon(stack, binary, home)
        support["invoke"](cli, project, "project", "add")
        support["invoke"](cli, project, "project", "import", source)
        def call(tool, **args):
            return api.call(tool,project,**args)
        rows=call("task_list",limit=100)["items"]
        task=next(row["id"] for row in rows if row["title"]=="Imported task")
        child=next(row["id"] for row in rows if row["type"]=="milestone")
        defect=next(row["id"] for row in rows if row["type"]=="defect")
        owner_note={"kind":"owner"}
        assert "Original objective" in call("task_show",task=task)["desc"]
        imported_at=call("task_show",task=task)["created_at"]
        assert imported_at, imported_at
        waiting=next(row["id"] for row in rows if row["title"]=="Imported wait")
        blocked,=call("project_status")["blocked"]
        assert blocked["id"]==waiting and blocked["reason"] is None and blocked["recorded_at"] >= imported_at, blocked
        assert call("task_show",task=child)["title"]=="Check result"
        assert call("task_show",task=defect)["severity"]=="high"
        assert any("Imported note" in r["text"] for r in call("timeline",event=["log"])["items"])
        def source_bytes(client, target):
            snapshot = client.call("artifact_read", target, task=task, name="tasks.md", offset=0, length=65536)
            return base64.b64decode(snapshot["bytes_base64"], validate=True)
        assert source_bytes(api, project) == resume.encode()
        assert all((source / relative).read_bytes() == data for relative, data in originals.items())
        assert notes.read_text() == "Keep the authored plan.\n"
        assert outside.read_text() == "External evidence\n"
        call("task_update",task=child,status="in-progress",reason="Work started",author=owner_note)
        for text in rules:
            call("task_note",task=child,text=text,author=owner_note)
        decision=call("task_add",type="decision", parent=child, author={"kind":"agent","agent":"fixture","session":"setup"},title="Ship?",options=["Yes","No"])
        call("task_answer",task=decision["id"],answer=1,author=owner_note,reason="Checked")
        for _ in range(2):
            call("task_log",task=task,text="New native log",request_key="once",author=owner_note)
        call("flow_start",author={"kind":"owner"}, task=child)
        call("flow_close",author={"kind":"owner"}, task=child,outcome="Ready")
        orphan=call("task_add",type="defect",title="Unassigned finding",desc="Provenance",
                    author={"kind":"agent","agent":"writer","session":"test"})["id"]
        for text in rules:
            call("task_note",task=orphan,text=text,author=owner_note)
        call("task_update",task=orphan,status="closed",reason="Review complete",disposition="rejected",author=owner_note)
        call("task_note",task=orphan,text="Still applies",author=owner_note)
        call("task_archive",task=task,reason="Closed",archive_disposition="cancelled",author=owner_note)
        call("task_reopen",task=task,next="Inspect again",reason="Review",author=owner_note)
        assert source_bytes(api, project) == resume.encode()
        assert all((source / relative).read_bytes() == data for relative, data in originals.items())

    restored=directory/"restore"
    (restored/".ori").mkdir(parents=True)
    with closing(sqlite3.connect(ledger/"ledger.db")) as s, closing(sqlite3.connect(restored/".ori/ledger.db")) as d:
        s.backup(d)
    if (ledger/"storage").exists():
        shutil.copytree(ledger/"storage",restored/".ori/storage")
    with ExitStack() as stack:
        cli,api=daemon(stack,binary,home)
        for target in (project,restored):
            support["invoke"](cli,target,"project", "add")
            assert [n["text"] for n in api.call("task_show",target,task=child)["notes"]]==rules
            assert [n["text"] for n in api.call("task_show",target,task=orphan)["notes"]]==rules+["Still applies"]
            assert api.call("task_show",target,task=decision["id"])["answer"]=="Yes"
            reopened_flow = api.call("flow_status", target, task=child)
            assert reopened_flow["state"] == "absent", reopened_flow
            events=api.call("task_history",target,task=child)["events"]
            assert any(e["type"]=="flow_close" and e["state"]=="closed" for e in events),events
            assert [e["text"] for e in api.call("timeline",target,event=["log"])["items"]].count("New native log")==1
            assert source_bytes(api, target) == resume.encode()
            assert not [p for p in (target / ".ori").rglob("*") if p.is_symlink()]
    assert all((source / relative).read_bytes() == data for relative, data in originals.items())
    assert not list((restored / "agents/ledger/tasks").glob("*/tasks.md"))


if __name__ == "__main__":
    parser=argparse.ArgumentParser()
    parser.add_argument("binary")
    options=parser.parse_args()
    binary=str(Path(options.binary).resolve(strict=True))
    for layout in ("loose","nested"):
        with tempfile.TemporaryDirectory(prefix="ori-imported-tasks-") as temp:
            check(binary,Path(temp).resolve(),layout)
    print("Verified external and nested snapshots, native writes, immutable original bytes, restored artifacts and task history.")
