"""Check task tree ordering and continuation through the public MCP endpoint."""
from contextlib import ExitStack, closing
import os
from pathlib import Path
import sqlite3
import sys
import tempfile

from support.paging import Pages
from support.daemon import start_daemon as start
from support.harness import Mcp, invoke


def ordered(api, project, **filters):
    pages_seen = Pages(12)
    labels = []
    cursor = None
    while True:
        page = api.call("task_list", project, limit=1, **filters,
                        **({"cursor": cursor} if cursor else {}))
        pages_seen.accept(page["items"], page["next_cursor"])
        labels.extend(item["title"] for item in page["items"])
        cursor = page["next_cursor"]
        if not cursor:
            return labels


def run(binary, root):
    project = root / "project"
    project.mkdir()
    home = root / "home"
    labels = ("Z-01", "Y-01", "X-01", "W-01", "V-01", "U-01", "P-01", "C-01", "B-01", "A-01")
    ranks = ("in-progress",) * 5 + ("blocked", "paused", "planned", "closed", "closed")
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        invoke(cli, project, "project", "add")
        api = Mcp(cli)
        ids = {}
        for label, status in zip(labels, ranks):
            ids[label] = api.add_task(project, label, "tree fixture")
            if status != "planned":
                disposition = {"disposition": "rejected"} if label == "A-01" else {}
                api.call("task_update", project, author={"kind":"owner"}, task=ids[label], status=status, **disposition)
        for label in ("S-Z", "S-A"):
            api.add_task(project, label, "tree fixture", kind="sub_task", parent=ids["X-01"])

    # Equal timestamps exercise the deterministic label tie-breaker.
    with closing(sqlite3.connect(project / ".ori/ledger.db")) as db:
        mismatches = db.execute("""SELECT n.id FROM work_nodes n WHERE n.current_status IS NOT
            (SELECT h.new_status FROM entry_status_history h WHERE h.entry_id=n.id ORDER BY h.id DESC LIMIT 1)""").fetchall()
        assert mismatches == []
        for label, when in (("Z-01", "2024-06-01T10:00:00.000Z"), ("Y-01", "2024-06-01T10:00:00.001Z"),
                            ("X-01", "2024-06-01T10:00:00.003Z"), ("W-01","2024-06-01T10:00:00.003Z"),
                            ("V-01", "2024-06-01T10:00:00.002Z")):
            row, event = db.execute("""SELECT h.id,h.source_event FROM entry_status_history h
                JOIN work_nodes n ON n.id=h.entry_id JOIN task_ids t ON t.owner=n.id WHERE t.public_id=? ORDER BY h.id DESC LIMIT 1""", (ids[label],)).fetchone()
            db.execute("UPDATE entry_status_history SET recorded_at=? WHERE id=?", (when, row))
            db.execute("UPDATE work_events SET event=json_set(event,'$.recorded_at',?) WHERE id=?", (when, event))
        db.commit()

    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        api = Mcp(cli)
        roots = ["X-01", "W-01", "V-01", "Y-01", "Z-01", "U-01", "P-01", "C-01", "B-01", "A-01"]
        result = ordered(api, project, children=True)
        assert result == roots, (result, roots)
        ordered_roots = api.send("tools/call", {"name":"task_list", "arguments":{"all":True, "root":True, "project_order":[]}})["structuredContent"]
        assert [row["title"] for row in ordered_roots["items"]] == roots
        assert ordered_roots["unavailable"] == []
        closed = api.call("task_list", project, children=True, status="closed", limit=10)["items"]
        assert [(item["title"], item["disposition"]) for item in closed] == [("B-01", None), ("A-01", "rejected")], closed
        assert ordered(api, project) == roots[:1] + ["S-Z", "S-A"] + roots[1:]
        assert ordered(api, project, text="S-Z") == ["X-01", "S-Z"]
        api.call("task_update", project, author={"kind":"owner"}, task=ids["A-01"], status="paused")
        assert ordered(api, project, children=True)[6:8] == ["A-01", "P-01"]


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-task-order-") as directory:
        run(str(Path(sys.argv[1]).resolve()), Path(directory).resolve())
    print("Task ranks, timestamps, nested tree and single-item cursors passed.")
