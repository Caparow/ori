"""Check task tree ordering and continuation through the public MCP endpoint."""
from contextlib import ExitStack, closing
import json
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


def history_pages(api, scope, expected):
    def listing(**changes):
        reply = api.send("tools/call", {"name": "task_list", "arguments": {**scope, **changes}})
        assert not reply.get("isError"), reply["structuredContent"]
        page = reply["structuredContent"]
        assert not page["unavailable"]
        return page

    first = listing(limit=1)
    assert first == listing(limit=1, include_status_history=False)
    cursor = first["next_cursor"]
    assert cursor and listing(limit=1, cursor=cursor) == listing(limit=1, cursor=cursor, include_status_history=False)
    dated = listing(limit=1, include_status_history=True)
    for token, include in ((cursor, True), (dated["next_cursor"], False)):
        reply = api.send("tools/call", {"name": "task_list", "arguments": {
            **scope, "cursor": token, "include_status_history": include, "limit": 1}})
        assert reply["isError"] and reply["structuredContent"]["code"] == "cursor_stale", reply

    plain = listing()
    assert plain["next_cursor"] is None and all("status_history" not in item for item in plain["items"])
    rows = []
    pages = Pages(len(plain["items"]))
    page = listing(include_status_history=True)
    assert page["next_cursor"]
    while True:
        items, cursor = page["items"], page["next_cursor"]
        pages.accept(items, cursor)
        assert items and sum(len(json.dumps(row, separators=(",", ":"), ensure_ascii=False).encode())
                             for row in items) <= 64 * 1024
        for row in items:
            key = row["project"], row["id"]
            assert row.pop("status_history") == expected[key], key
        rows.extend(items)
        if cursor is None:
            break
        page = listing(include_status_history=True, cursor=cursor)
    assert rows == plain["items"]
    return [(row["project"], row["id"]) for row in rows]


def status_history(binary, root):
    a, b = root / "alpha", root / "beta"
    home = root / "history-home"
    owner = {"kind": "owner"}
    with ExitStack() as stack:
        api = Mcp(start(stack, binary, home, os.environ))
        for path in (a, b):
            path.mkdir()
            api.call("project_add", path, key="CASE")
        # The ordinary rows fit in 64 KiB. Two long histories force a byte-based continuation.
        ids = [api.add_task(a, f"{i} " + "🍐" * 470, "🍐" * 512) for i in range(14)]
        assert api.add_task(b, "Different project", "", status="blocked") == ids[0]
        for task, count in zip(ids[:2], (32, 33)):
            for status in (["closed", "paused"] * 15 + ["in-progress", "planned"])[:count - 1]:
                api.call("task_update", a, author=owner, task=task, status=status)
        archived = api.add_task(a, "Archived child", "", kind="sub_task", parent=ids[2], status="in-progress")
        blocked = api.add_task(a, "Inactive child", "", kind="sub_task", parent=ids[3], status="blocked")
        api.call("task_archive", a, author=owner, task=ids[2], archive_disposition="cancelled")
        api.call("task_update", a, author=owner, task=ids[3], status="closed")

    changes = {}
    for path in (a, b):
        with closing(sqlite3.connect(path / ".ori/ledger.db")) as db, db:
            if path == a:
                stamps = [None, "2024-06-01T10:00:00.1Z", "2024-06-01T10:00:00.100000000Z",
                          "2024-06-01T10:00:00.100000001Z", "2024-06-01T10:00:00.100000001Z"]
                events = db.execute("""SELECT h.id,h.source_event FROM entry_status_history h
                    JOIN task_ids t ON t.owner=h.entry_id WHERE t.public_id=? ORDER BY h.id LIMIT ?""",
                                    (ids[0], len(stamps))).fetchall()
                for (row, event), when in zip(events, stamps, strict=True):
                    db.execute("UPDATE entry_status_history SET recorded_at=? WHERE id=?", (when, row))
                    db.execute("UPDATE work_events SET event=json_set(event,'$.recorded_at',?) WHERE id=?", (when, event))
            for task, status, when in db.execute("""SELECT t.public_id,h.new_status,h.recorded_at FROM entry_status_history h
                JOIN task_ids t ON t.owner=h.entry_id ORDER BY h.id"""):
                changes.setdefault((str(path), task), []).append({"status": status, "recorded_at": when})
    assert [len(changes[str(a), task]) for task in ids[:2]] == [32, 33]
    other = (str(b), ids[0])
    active = {(str(a), task) for task in ids if task not in ids[2:4]} | {other}
    expected = {key: {"changes": values[-32:], "truncated": len(values) > 32, "current": key in active}
                for key, values in changes.items()}

    with ExitStack() as stack:
        api = Mcp(start(stack, binary, home, os.environ))
        tree = history_pages(api, {"project": str(a), "view": "all"}, expected)
        assert len(tree) == len(ids) + 2 and set(tree) == {(str(a), task) for task in [*ids, archived, blocked]}
        merged = history_pages(api, {"all": True, "root": True}, expected)
        sequential = history_pages(api, {"all": True, "root": True, "project_order": [str(b)]}, expected)
        roots = [key for key in tree if key[1] in ids]
        assert sequential == [other, *roots]
        assert merged == [roots[0], other, *roots[1:]]
        context = api.call("task_list", a, status="blocked", tree_context=True, include_status_history=True)["items"]
        assert [(r["id"], r["context"]) for r in context] == [(ids[3], True), (blocked, False)]
        for row in context:
            assert row["status_history"] == expected[str(a), row["id"]]
        branch = api.call("task_list", a, view="archived", include_status_history=True)["items"]
        assert [(r["id"], r["status"]) for r in branch] == [(ids[2], "closed"), (archived, "in-progress")]
        assert all(r["archived"] and not r["status_history"]["current"] for r in branch)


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
        status_history(str(Path(sys.argv[1]).resolve()), Path(directory).resolve())
    print("Task ranks, status history, nested tree and continuation passed.")
