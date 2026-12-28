#!/usr/bin/env python3
"""Verify the timeline, task tree and decision scopes via the public CLI and MCP."""
from contextlib import ExitStack, closing
from collections import Counter
from hashlib import sha256
import json
import os
from pathlib import Path
from support.paging import Chunks, Pages
from support.backup import backup
from support.static_snapshot import entry as snapshot_entry, write
import shutil
import sqlite3
import subprocess
import sys
import tempfile

from support.daemon import start_daemon as start
from support.harness import Mcp, invoke


def check(binary):
    owner = {"kind": "owner"}
    with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
        root = Path(directory).resolve()
        cli = start(stack, binary, root / "home", os.environ)
        api = Mcp(cli)
        a, b = root / "alpha", root / "beta"
        for project in (a, b):
            project.mkdir()
            subprocess.run([*cli, "project", "add", "--key", "EDIT"], cwd=project, check=True, capture_output=True, timeout=15)
            task = api.add_task(project, "Edit", "Plan delivery", status="planned")
        child = api.add_task(a, "Review", "X" * 600 + " später MÖWE", kind="milestone", parent=task)
        deep = api.call("task_list", a, text="möwe")["items"]
        assert [entry["id"] for entry in deep] == [task, child], deep
        for address, label in [(task, "Parent"), (child, "First"), (child, "Second")]:
            api.call("task_add", a, type="decision", parent=address, author={"kind":"agent","agent":"fixture","session":"setup"}, title=label, options=["A", "B"])
        decisions = api.call("timeline", a, groups=["decisions"])["items"]
        assert len(decisions) == 3 and all(row["type"] == "created" and row["task_type"] == "decision" for row in decisions)
        first = api.call("task_decisions", a, task=child)["items"][0]
        api.call("task_answer", a, task=first["id"], answer=2, author=owner, reason="Review")
        assert [d["title"] for d in api.call("task_decisions", a, task=task, direct=True)["items"]] == ["Parent"]
        items = api.call("task_decisions", a, task=task, limit=1)
        ordered = []
        pages_seen = Pages(3)
        while True:
            pages_seen.accept(items["items"], items["next_cursor"])
            ordered.extend(d["title"] for d in items["items"])
            if not items["next_cursor"]:
                break
            items = api.call("task_decisions", a, task=task, limit=1, cursor=items["next_cursor"])
        assert ordered == ["Parent", "Second", "First"], ordered
        api.call("task_update", a, task=child, status="blocked", reason="Waiting for review", author=owner)
        api.call("task_log", a, task=task, text="First root message", author={"kind":"owner"})
        api.call("task_log", b, task=task, text="Second root message", author={"kind":"owner"})
        direct = api.call("timeline", a, task=child)["items"]
        assert all(it["task_id"] == child for it in direct)
        status = next(it for it in direct if it["type"] == "status")
        assert (status["previous_status"], status["new_status"], status["description"]) == ("planned", "blocked", "Waiting for review")
        assert "T" in status.get("recorded_at") and status.get("recorded_at").endswith("Z")
        assert any((it["question"], it["answer"]) == ("First", "B") for it in api.call("timeline", a, task=first["id"])["items"])
        dashboard = api.call("project_status", a)
        assert dashboard["counts"]["blocked"] == 1 and dashboard["counts"]["open_tasks"] == 1, dashboard
        assert dashboard["counts"]["open_decisions"] == 2
        leaf = api.add_task(a, "Retained child", "Still planned", kind="sub_task", parent=child)
        leaf_question=api.call("task_add",a,type="decision", parent=leaf, author={"kind":"agent","agent":"fixture","session":"setup"},title="Retained?",options=["Yes","No"])
        api.call("task_update", a, task=child, status="closed", disposition="rejected", reason="Removed from scope", author=owner)
        assert api.call("project_status", a)["counts"]["open_decisions"] == 1
        retained=api.call("task_decisions",a,task=child)["items"]
        assert [v["title"] for v in retained] == ["Second","Retained?","First"]
        assert all(v["ancestor_historical"] for v in retained) and api.call("task_show", a, task=first["id"])["answer"]=="B"
        assert len(api.call("task_decisions",a,task=child,direct=True)["items"])==2
        assert [v["title"] for v in api.call("task_decisions",a,task=task,state="open")["items"]]==["Parent"]
        assert api.call("task_show", a, task=leaf)["historical"] and api.call("task_show", a, task=leaf)["status"]=="planned"
        for op,params in [("task_update",{"title":"Change?","author":owner}),
                          ("task_answer",{"answer":1,"author":owner,"reason":"view"}),
                          ("task_reopen",{"reason":"Change","author":owner})]:
            api.call(op,a,task=leaf_question["id"],error="conflict",**params)
        api.call("task_update", a, task=child,status="paused", reason="Continued", author=owner)
        assert not api.call("task_show", a, task=leaf)["historical"]
        api.call("task_answer",a,task=leaf_question["id"],answer=1,author=owner,reason="reopened")
        call = lambda *args: json.loads(subprocess.check_output([*cli, *args], cwd=a, timeout=15))
        page = call("timeline", "--json", "--all", "--event", "log", "--limit", "1")
        rest = call("timeline", "--json", "--all", "--event", "log", "--limit", "1", "--cursor", page["next_cursor"])
        assert len(page["items"]) == len(rest["items"]) == 1
        assert {i["text"] for i in page["items"] + rest["items"]} == {"First root message", "Second root message"}
        assert rest["next_cursor"] is None and [row["text"] for row in call("timeline", "--json", "--event", "log")["items"]] == ["First root message"]
        # Use a third project to import a historical log before native writes.
        old = root / "imported"
        old.mkdir()
        write(old/"snapshot", [snapshot_entry("old","History"),
              dict(record="log",author={"kind":"owner"},owner="old",text="Observed first step\n  with a continuation.",recorded_at="2025-04-03"),
              dict(record="log",author={"kind":"owner"},owner="old",text="Undated note"),
              dict(record="log",author={"kind":"owner"},owner="old",text="Recovered",recorded_at="2025-04-04T10:15:02+03:00")])
        invoke(cli,old,"project","add")
        invoke(cli,old,"project","import","snapshot")
        imported = api.call("timeline", old, event=["log"])["items"]
        assert len(imported) == 3, imported
        assert imported[0].get("recorded_at") == "2025-04-04T07:15:02.000000000Z"
        assert imported[1].get("recorded_date") == "2025-04-03" and imported[1].get("recorded_at") is None
        assert "with a continuation" in imported[1]["text"] and imported[2].get("recorded_date") is None
        assert all(v["task_id"] == "IMPORTED-T-1" for v in imported)
        human = subprocess.check_output([*cli, "timeline", "--event", "log"], cwd=old, text=True, timeout=15)
        for message, label in [("Recovered", "2025-04-04T07:15:02.000000000Z"), ("Observed first step", "2025-04-03"),
                               ("Undated note", "Undated")]:
            assert message in human and label in human
            lines = human.splitlines()
            index, = (i for i, line in enumerate(lines) if message in line)
            assert index and lines[index - 1].startswith(label + " "), human
        question = "Original question " + "界"*2200 + " first wording"
        answer = "Original answer " + "é"*2400 + " old answer"
        reason = "Earlier reason " + "Ω"*2200 + " old status"
        decision = api.call("task_add", a, type="decision", parent=leaf, author={"kind":"agent","agent":"fixture","session":"setup"}, title=question)["id"]
        api.call("task_answer",a,task=decision,answer=answer,author=owner,reason="Recorded")
        api.call("task_reopen",a,task=decision,reason="Changed",author=owner)
        api.call("task_update",a,task=decision,title="New wording",author=owner)
        api.call("task_update", a, task=leaf,status="blocked",reason=reason,author=owner)
        api.call("task_update", a, task=leaf,status="in-progress",reason="New status",author=owner)
        previous = api.call("timeline",a,task=leaf)["items"]
        decision_events = api.call("timeline", a, task=decision)["items"]
        assert decision_events and all(row["task_type"] == "decision" for row in decision_events)
        for entry, expected in [
            (next(e for e in decision_events if e["type"]=="task_answer"), question+"\n"+answer),
            (next(e for e in decision_events if e["type"]=="created"), question),
            (next(e for e in previous if e.get("new_status")=="blocked"), reason),
        ]:
            assert entry["truncated"]
            text = read_event(api, a, entry, 2017)
            event = json.loads(text)
            actual = {"task_answer": lambda: event["question"]+"\n"+event["answer"],
                      "created": lambda: event["title"], "status": lambda: event["reason"]}[event["type"]]()
            assert actual == expected
            api.call("task_read", a, task=task, cursor=entry["cursor"], error="cursor_stale")
        print("Verified timeline ordering, UTC/day/undated imports, exact history, task-only logs, descendants, tree search and status counts.")


def read_event(api, project, entry, limit):
    cursor, offset, text = entry["cursor"], 0, []
    progress = Chunks()
    while cursor:
        page = api.call("task_read", project, task=entry["task_id"], cursor=cursor, limit=limit)
        progress.accept(cursor, page)
        assert page["offset"] == offset
        size = len(page["text"].encode())
        assert 0 < size <= limit
        text.append(page["text"])
        offset += size
        cursor = page["next_cursor"]
    return "".join(text)


def mixed_timeline_pages(binary):
    with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
        root = Path(directory).resolve()
        project = root / "mixed"
        project.mkdir()
        instant = "2025-04-04T07:15:02.000000000Z"
        tied = [f"- {instant} note {n}" for n in range(5)]
        undated = "- Undated historical note"
        write(project/"snapshot",[snapshot_entry("old","Imported task"),
              *(dict(record="log",author={"kind":"owner"},owner="old",text=text,recorded_at=instant) for text in tied),
              dict(record="log",author={"kind":"owner"},owner="old",text=undated)])
        cli = start(stack, binary, root / "home", os.environ)
        api = Mcp(cli)
        invoke(cli, project, "project", "add")
        invoke(cli,project,"project","import","snapshot")
        first = api.call("task_list", project)["items"][0]["id"]
        other = api.add_task(project, "Another owner", "No imported log")
        for task in (first, other):
            api.call("task_log", project, task=task, text="Same message", author={"kind":"owner"})
        for kind, scope in [("all", {}), ("log", {"task": first}), ("log", {"task": other})]:
            args = dict(event=["log","created","import"] if kind=="all" else ["log"], **scope)
            expected = api.call("timeline", project, limit=100, **args)["items"]
            pages_seen = Pages(len(expected))
            actual, cursor = [], None
            while True:
                page = api.call("timeline", project, limit=1, **args, **({"cursor":cursor} if cursor else {}))
                pages_seen.accept(page["items"], page["next_cursor"])
                actual.extend(page["items"])
                cursor = page["next_cursor"]
                if cursor is None:
                    break
            assert actual == expected
            if scope.get("task") == other:
                assert [item["text"] for item in actual] == ["Same message"]
            else:
                dated = [row for row in actual if row.get("recorded_at") == instant]
                assert [row["text"] for row in dated] == list(reversed(tied))
                assert len({row["event_id"] for row in dated}) == len(tied)
                oldest = next(row for row in actual if row.get("text") == undated)
                assert oldest.get("recorded_date") is None and oldest.get("recorded_at") is None
        page = api.call("timeline", project, event=["log"], task=first, limit=1)
        api.call("task_log", project, task=first, text="New snapshot", author={"kind":"owner"})
        older = api.call("timeline", project, event=["log"],task=first,limit=1,cursor=page["next_cursor"])
        assert older["items"][0]["text"] == tied[-1]


def repeated_logs_after_restore(binary):
    with tempfile.TemporaryDirectory(prefix="ori-repeated-logs-") as directory:
        root = Path(directory).resolve()
        project, restored, home = root / "source", root / "restored", root / "home"
        folder = project / "snapshot/files"
        folder.mkdir(parents=True)
        repeated = "Reviewed Ω"
        dated = "- 2025-04-03 Saved review"
        original = f"# History\n- {repeated}\n{dated}\n".encode()
        (folder / "log.md").write_bytes(original)
        write(folder.parent,[snapshot_entry("review","Release review"),
              dict(record="log",author={"kind":"owner"},owner="review",text=f"- {repeated}"),
              dict(record="log",author={"kind":"owner"},owner="review",text=dated,recorded_at="2025-04-03")],
              [(folder/"log.md","log.md","review")])
        multiline = "Notes from review\n- Includes a list item\n## More evidence"
        with ExitStack() as stack:
            cli = start(stack, binary, home, os.environ)
            invoke(cli, project, "project", "add")
            api = Mcp(cli)
            invoke(cli,project,"project","import",folder.parent)
            owner = api.call("task_list", project)["items"][0]["id"]
            for text in (repeated, multiline, repeated):
                api.call("task_log", project, task=owner, text=text, author={"kind":"owner"})
        source = project / ".ori"
        copy = restored / ".ori"
        copy.mkdir(parents=True)
        backup(source / "ledger.db", copy / "ledger.db")
        shutil.copytree(source / "storage", copy / "storage")
        with ExitStack() as stack:
            cli = start(stack, binary, home, os.environ)
            invoke(cli, restored, "project", "add")
        db_path = source / "ledger.db"
        with closing(sqlite3.connect(db_path)) as db:
            indexes = {name for name, in db.execute("SELECT name FROM sqlite_schema WHERE type='index'")}
            obsolete = {"event_activity_time", "event_activity_log", "status_activity_time", "status_activity_owner"}
            assert not indexes & obsolete, indexes & obsolete
            assert "status_source_event" in indexes
            assert "event_activity_owner" in indexes
            db.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        digest = sha256(db_path.read_bytes()).hexdigest()
        db_path.chmod(0o444)
        try:
            with ExitStack() as stack:
                api = Mcp(start(stack, binary, home, os.environ))
                for target in (project, restored):
                    rows = api.call("timeline", target, event=["log"], task=owner)["items"]
                    assert Counter(r["text"] for r in rows) == Counter([f"- {repeated}", dated, repeated, repeated, multiline])
                    assert len({r["event_id"] for r in rows}) == 5
                    assert all(r["task_id"] == owner for r in rows)
                    note = next(r for r in rows if r["text"] == dated)
                    assert note["recorded_date"] == "2025-04-03" and note.get("recorded_at") is None
                    assert api.call("artifact_show", target, task=owner, name="log.md")["sha256"] == sha256(original).hexdigest()
            assert sha256(db_path.read_bytes()).hexdigest() == digest
            assert (folder / "log.md").read_bytes() == original
        finally:
            db_path.chmod(0o644)


def full_logs(binary):
    with tempfile.TemporaryDirectory(prefix="ori-log-read-") as directory:
        root=Path(directory).resolve()
        project,home=root/"project",root/"home"
        project.mkdir()
        task, other = "PROJECT-T-1", "PROJECT-T-2"
        message="x"*1023+"🧭"+"Ö漢"*18000+"\nLast line"
        original="- "+"x"*1021+"🧭"+"ß"*9000
        write(project/"snapshot",[snapshot_entry("old","Read history"),dict(record="log",author={"kind":"owner"},owner="old",text=original)])
        with ExitStack() as stack:
            cli=start(stack,binary,home,os.environ)
            invoke(cli,project,"project", "add")
            api=Mcp(cli)
            invoke(cli,project,"project","import","snapshot")
            assert api.add_task(project, "Another task", "Read history") == other
            api.call("task_log", project, task=task, text=message, author={"kind":"owner"})
        with ExitStack() as stack:
            cli=start(stack,binary,home,os.environ)
            invoke(cli,project,"project", "add")
            api=Mcp(cli)
            page=api.call("timeline",project,event=["log"])["items"]
            assert len(page)==2,page
            assert len({item["event_id"] for item in page}) == 2
            assert sum(item.get("recorded_at") is None for item in page) == 1
            for item in page:
                expected = original if item.get("recorded_at") is None else message
                assert item["truncated"]
                assert item["text"] == expected.encode()[:1024].decode("utf8", "ignore")
                first = json.loads(invoke(cli, project, "task", "read", task,
                    "--cursor", item["cursor"], "--offset", "0", "--limit", "1024", "--json"))
                raw = read_event(api, project, item, 8481)
                assert first["text"] == raw.encode()[:1024].decode("utf8", "ignore")
                assert raw.startswith(first["text"]) and first["next_cursor"]
                assert json.loads(raw)["text"] == expected and first["total"] == len(raw.encode())
                split = raw.encode().index("🧭".encode()) + 1
                for args, code in [({"task":other}, "cursor_stale"), ({"offset":split}, "invalid_argument"),
                                   ({"limit":65537}, "invalid_argument")]:
                    api.call("task_read", project, cursor=item["cursor"], error=code, **({"task":task} | args))
            api.call("task_log",project,task=task,text="Advanced ledger", author={"kind":"owner"})
            for item in page:
                assert json.loads(read_event(api, project, item, 8481))["event_id"] == item["event_id"]
        print("Verified UTF-8 log previews, full messages, offsets, CLI/MCP, owner and stale tokens.")


if __name__ == "__main__":
    binary = str(Path(sys.argv[1]).resolve())
    check(binary)
    mixed_timeline_pages(binary)
    repeated_logs_after_restore(binary)
    full_logs(binary)
