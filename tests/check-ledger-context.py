"""Restore context from a static task tree and closed findings through public MCP."""
from base64 import b64decode
from contextlib import ExitStack
from hashlib import sha256
import json
import os
from pathlib import Path
from support.static_snapshot import entry, write
import runpy
import sys
import tempfile


support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
def check(binary, root):
    project = root / "project"
    project.mkdir()
    agents = project / "snapshot"
    sources = {"tasks/SYNC-07/trace.md":"Device trace", "notes.txt":"Project evidence"}
    for name,body in sources.items():
        target=agents/"files"/name
        target.parent.mkdir(parents=True,exist_ok=True)
        target.write_text(body)
    records = [
        entry("task","Recover interrupted sync",status="blocked",desc="Resume the last confirmed frame.\nVerify continuity at the device boundary."),
        entry("m","Restore the session",type="milestone",parent="task",status="in-progress"),
        entry("pr","Handle reconnect",type="pull_request",parent="m"),
        entry("sub","Restore the offset",type="sub_task",parent="pr",status="paused"),
        entry("d","Offset can point backwards",type="defect",parent="sub",
              finding=dict(kind="defect",affected="sub",severity="high",blocking=True,evidence="device trace at frame 27")),
        entry("p","Transport queue",type="backlog_item",desc="Example only",finding=dict(kind="improvement",blocking=False,affected="sub")),
        entry("closed","Postpone compression",type="backlog_item",desc="Deferred until the next protocol revision.",
              finding=dict(kind="proposal"),parent="task",status="closed",disposition="rejected"),
    ]
    for owner,text in [("task","Recover after disconnect"),("task","Preserve bytes"),("sub","Keep the checksum"),
                       ("sub","Keep the checksum"),("p","Profile before tuning"),("closed","Retain the rejection")]:
        records.append(dict(record="note",owner=owner,text=text,author={"kind":"owner"},recorded_at="2025-01-01T00:00:00Z"))
    for text in ["## Driver handoff","- Round 1 — Inspected the device trace"]:
        records.append(dict(record="log",author={"kind":"owner"},owner="task",text=text))
    write(agents,records,[(agents/"files"/name,Path(name).name,"task" if name.startswith("tasks/") else None) for name in sources])
    home = root / "registry"
    def read_context(api):
        def call(tool, **args):
            return api.call(tool, project, **args)
        rows = call("task_list", limit=100)["items"]
        def by_title(title):
            match, = [row for row in rows if row["title"] == title]
            return call("task_show", task=match["id"])
        def notes(task):
            assert all(n["author"] == {"kind": "owner"} for n in task["notes"])
            return [n["text"] for n in task["notes"]]
        task = by_title("Recover interrupted sync")
        assert task["title"] == "Recover interrupted sync" and task["status"] == "blocked", task
        assert notes(task) == ["Recover after disconnect", "Preserve bytes"]
        assert task["desc"] == "Resume the last confirmed frame.\nVerify continuity at the device boundary."
        assert task["id"]=="PROJECT-T-1"
        assert by_title("Restore the session")["status"] == "in-progress"
        pull = by_title("Handle reconnect")
        assert pull["title"] == "Handle reconnect" and pull["parent"]==by_title("Restore the session")["id"]
        sub = by_title("Restore the offset")
        assert sub["status"] == "paused" and notes(sub) == ["Keep the checksum", "Keep the checksum"]
        defect = by_title("Offset can point backwards")
        finding = defect
        assert finding["affected"] == sub["id"] and finding["severity"] == "high" and finding["blocking"] is True
        assert finding["evidence"] == "device trace at frame 27" and defect["parent"]==sub["id"]
        siblings = call("task_list", parent=task["id"])["items"]
        assert {row["type"]: row["status"] for row in siblings} == {"milestone":"in-progress", "backlog_item":"closed"}, siblings
        proposal = next(call("task_show", task=row["id"]) for row in rows if row["type"] == "backlog_item" and row["status"] != "closed")
        assert notes(proposal) == ["Profile before tuning"]
        assert proposal["finding_kind"] == "improvement" and proposal["blocking"] is False
        assert proposal["affected"] == sub["id"]
        assert "Example only" in proposal["desc"] and "Profile before tuning" not in proposal["desc"]
        archived = by_title("Postpone compression")
        assert archived["title"] == "Postpone compression" and archived["desc"] == "Deferred until the next protocol revision."
        assert archived["status"] == "closed" and archived["disposition"] == "rejected" and archived["origin"] == archived["id"], archived
        assert notes(archived) == ["Retain the rejection"] and archived["affected"] is None
        logs = call("timeline", task=task["id"], event=["log"])["items"]
        assert {event["text"] for event in logs} == {"## Driver handoff", "- Round 1 — Inspected the device trace"}, logs
        for path, original in sources.items():
            assert (agents / "files" / path).read_bytes() == original.encode(), path
            parts = Path(path).parts
            owner = {"task":task["id"]} if parts[:2] == ("tasks", "SYNC-07") else {}
            name = "/".join(parts[2:]) if owner else path
            read = call("artifact_read", name=name, offset=0, length=65536, **owner)
            assert b64decode(read["bytes_base64"]) == original.encode(), path

    for first in [True, False]:
        with ExitStack() as stack:
            cli = support["start"](stack, binary, home, os.environ)
            if first:
                support["invoke"](cli, project, "project", "add")
                support["invoke"](cli, project,"project","import",agents)
            read_context(support["Mcp"](cli))


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-migrated-context-") as directory:
        check(str(Path(sys.argv[1]).resolve()), Path(directory).resolve())
    print("Restored task tree, findings, origin, requirements and history through fresh client sessions.")
