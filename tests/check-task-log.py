"""Verify append-only task log bytes, keyed replay, historical reads and restart recovery."""
from contextlib import ExitStack, closing
import hashlib
from pathlib import Path
import sqlite3
import sys
import tempfile


from support.paging import Chunks
from support.backup import backup
from support.harness import connect, invoke


def verify(binary, root):
    project = root / "project"
    project.mkdir()
    db_path = project / ".ori" / "ledger.db"
    message = "".join("Δ🧭漢" + hashlib.sha256(str(i).encode()).hexdigest() for i in range(1000))

    actor = {"kind": "agent", "agent": "reviewer", "session": "regression-log"}

    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "home")
        invoke(cli, project, "project", "add")
        owner = api.call("task_add", project, type="task", title="Task log", desc="Verify logged bytes",
                         author={"kind":"agent","agent":"test","session":"log"})["id"]
        path = f"tasks/{owner}/log.md"
        output = project / ".ori" / path
        arguments = dict(task=owner, text=message, request_key="log-once")
        first = api.call("task_log", project, **arguments, author=actor)
        assert first["event"]["author"] == actor
        log_reply = api.call("task_log", project, **arguments, author=actor)
        assert log_reply == first
        api.call("task_log", project, task=owner, text="Other message", request_key="log-once",
                 author=actor, error="conflict")
        assert not output.exists()
    with closing(sqlite3.connect(db_path)) as db:
        occurrences = {}
        for (table,) in db.execute("SELECT name FROM sqlite_schema WHERE type='table'"):
            quoted = '"' + table.replace('"', '""') + '"'
            for row in db.execute("SELECT * FROM " + quoted):
                for value in row:
                    blob = value.encode() if isinstance(value, str) else value
                    if isinstance(blob, bytes) and message.encode() in blob:
                        occurrences[table] = occurrences.get(table, 0) + blob.count(message.encode())
        assert occurrences == {"task_log_messages": 1}, occurrences
    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "home")
        invoke(cli, project, "project", "add")
        log_reply = api.call("task_log", project, **arguments, author=actor)
        assert log_reply == first
        api.call("task_log",project,task=owner,text="Verified the handoff", author={"kind":"owner"})
        assert not output.exists()
        event = next(row for row in api.call("task_history", project, task=owner)["events"] if row["type"] == "log" and row["revision"] == first["revision"])
        assert event["author"] == actor
        timeline = api.call("timeline", project, task=owner, event=["log"])["items"]
        preview, = (row for row in timeline if row["event_id"] == first["event_id"])
        assert preview["text"] == message.encode()[:1024].decode("utf8", "ignore")
        assert next(row["author"] for row in timeline if row["text"] == message[:len(row["text"])]) == actor
        assert next(row["author"] for row in timeline if row["text"] == "Verified the handoff") == {"kind":"owner"}
        field = next(c for c in event["continuations"] if c["field"] == "/text")
        text = event["text"]
        cursor = field["cursor"]
        progress = Chunks(field)
        while cursor:
            part = api.call("task_read", project, task=owner, cursor=cursor)
            progress.accept(cursor, part)
            text += part["text"]
            cursor = part["next_cursor"]
        assert text == message

        relocated = root / "relocated"
        base = relocated / ".ori"
        base.mkdir(parents=True)
        backup(db_path, base / "ledger.db")
        invoke(cli, relocated, "project", "add")
        replay = api.call("task_log", relocated, **arguments, author=actor)
        assert replay["project"] == str(relocated) and replay["event_id"] == first["event_id"]
        assert "log_receipt" not in replay
        field = next(c for c in replay["event"]["continuations"] if c["field"] == "/text")
        text = replay["event"]["text"]
        cursor = field["cursor"]
        progress = Chunks(field)
        while cursor:
            part = api.call("task_read", relocated, task=owner, cursor=cursor)
            progress.accept(cursor, part)
            text += part["text"]
            cursor = part["next_cursor"]
        assert text == message


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-task-log-") as tmp:
        verify(str(Path(sys.argv[1]).resolve()), Path(tmp).resolve())
    print("Task log append, single-copy SQL storage, indexed history, replay and SQL restart recovery passed.")
