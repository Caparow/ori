"""Resume public cursors against the same and different projects, owners, filters and fields."""
import argparse
import json
from contextlib import ExitStack
from itertools import permutations
import os
from pathlib import Path
import runpy
import tempfile
import time


support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))


def check(binary, root):
    with ExitStack() as stack:
        cli = support["start"](stack, binary, root / "home", os.environ)
        mcp = support["Mcp"](cli)
        a, b = root / "alpha", root / "beta"
        task = "CASE-T-1"
        child = "CASE-S-2"
        other = "CASE-T-3"
        fields = []
        for project, letter in [(a, "A"), (b, "B")]:
            project.mkdir()
            support["invoke"](cli, project, "project", "add", "--key", "CASE")
            for addr in (task, child, other):
                body = letter * 9000
                added = mcp.call("task_add", project, type="sub_task" if addr == child else "task",
                                 **({"parent": task} if addr == child else {}), desc=body, title=letter * 5000,
                                 author={"kind":"agent","agent":"writer","session":"page"})
                assert added["id"] == addr
                mcp.call("flow_start", project, author={"kind":"owner"}, task=addr)
                paused = mcp.call("flow_pause", project, author={"kind":"owner"}, task=addr, checkpoint=body)
                if addr != child:
                    mcp.call("task_log", project, task=addr, text=body, author={"kind":"owner"})
                if project == a and addr == child:
                    fields.append((mcp.call("task_show", project, task=child)["continuations"][0], child))
                    fields.append((paused["continuations"][0], child))
            for i in range(2):
                mcp.call("task_note", project, task=task, text=f"CASE-01 case evidence {i}", author={"kind":"owner"})
                mcp.call("artifact_add", project, author={"kind":"owner"}, task=task, name=f"e{i}", filename="e.bin", bytes_base64="YQ==")
                mcp.call("task_add", project, type="decision", parent=task, author={"kind":"agent","agent":"fixture","session":"setup"}, title=f"Policy {i}", options=["One", "Two"])

        for project in (a,b):
            deadline = time.monotonic() + 30
            while True:
                hits = mcp.call("search_query", project, text="CASE-01", mode="exact", limit=20)
                if len(hits["items"]) >= 2:
                    break
                assert time.monotonic() < deadline, hits
                time.sleep(.05)

        def listing(*flags):
            return json.loads(support["invoke"](cli, a, "task", "list", *flags, "--json"))

        default = listing()
        assert default == listing("--exclude-decisions", "false")
        assert {r["title"] for r in default["items"] if r["type"] == "decision"} == {"Policy 0", "Policy 1"}
        projected = mcp.call("task_list", a, exclude_decisions=True)
        def parents(page):
            return [(row["id"], row["parent"]) for row in page["items"]]
        assert parents(listing("--exclude-decisions")) == parents(projected)
        assert parents(projected) == [(r["id"], r["parent"]) for r in default["items"] if r["type"] != "decision"]
        cursor = {}
        while True:
            page = mcp.call("task_list", a, limit=1, **cursor)
            assert page == mcp.call("task_list", a, limit=1, exclude_decisions=False, **cursor)
            if page["next_cursor"] is None:
                break
            cursor = {"cursor": page["next_cursor"]}

        cases = [
            ("task_list", {}, {"exclude_decisions": True}),
            ("task_list", {"exclude_decisions": True}, {}),
            ("task_list", {"exclude_decisions": False}, {"exclude_decisions": True}),
            ("task_list", {"exclude_decisions": True}, {"exclude_decisions": False}),
            ("task_list", {}, {"task": task}),
            ("flow_list", {}, {"state": "closed"}),
            ("artifact_list", {"task": task}, {"task": other}),
            ("task_decisions", {"task": task}, {"task": other}),
            ("task_history", {"task": task}, {"task": other}),
            ("recap", {"task": task}, {"task": other}),
            ("recap", {"task": task, "descendants": True}, {"task": task, "descendants": True, "event": ["log"]}),
            ("timeline", {"task": task}, {"task": other}),
            ("timeline", {"task": task, "descendants": True}, {"task": other, "descendants": True}),
            ("task_list", {"type": "task", "tree_context": True}, {"type": "sub_task", "tree_context": True}),
            ("search_query", {"text":"CASE-01","mode":"exact"}, {"text":"CASE-02","mode":"exact"}),
        ]
        pages = {}
        for tool, filters, changed in cases:
            first = mcp.call(tool, a, **filters, limit=1)
            cursor = first["next_cursor"]
            assert cursor, (tool, first)
            mcp.call(tool, a, **filters, limit=1, cursor=cursor)
            mcp.call(tool, b, **filters, limit=1, cursor=cursor, error="cursor_stale")
            mcp.call(tool, a, **changed, limit=1, cursor=cursor, error="cursor_stale")
            pages[tool] = cursor
        # These pairs share cursor structures and can receive identical query arguments.
        for src, target in permutations(("task_list", "task_history", "task_decisions", "artifact_list"), 2):
            mcp.call(target, a, task=task, limit=1, cursor=pages[src], error="cursor_stale")

        for src, target in permutations(("timeline", "recap")):
            error = mcp.call(target, a, task=task, descendants=True, limit=1, cursor=pages[src], error="cursor_stale")
            assert error["message"] == "continuation belongs to another operation", error

        log = mcp.call("task_log", a, task=task, text="A" * 9000, author={"kind":"owner"})
        mcp.call("task_update", a, author={"kind":"owner"}, task=child, next="A" * 9000)
        history = mcp.call("task_history", a, task=child)
        event = next(e for e in history["events"] if e["type"] == "updated")
        event_field = event["continuations"][0]
        flow = mcp.call("flow_status", a, task=child)
        record = mcp.call("task_show", a, task=child)
        fields.extend([(event_field, child), (log["event"]["continuations"][0], task), (flow["continuations"][0], child)])
        fields.extend((c, child) for c in record["continuations"])
        # The initial add cursor becomes stale after the update changes the record revision.
        mcp.call("task_read", a, task=child, cursor=fields.pop(0)[0]["cursor"], error="cursor_stale")
        for field, addr in fields:
            cursor = field["cursor"]
            assert isinstance(cursor,str)
            result = mcp.call("task_read", a, task=addr, cursor=cursor)
            assert result["text"] and set(result["text"]) == {"A"}, (cursor, result)
            mcp.call("task_read", b, task=addr, cursor=cursor, error="cursor_stale")
            wrong_owner = task if addr == other else other
            mcp.call("task_read", a, task=wrong_owner, cursor=cursor, error="cursor_stale")
            # A truncated token must not be accepted as a different field.
            mcp.call("task_read", a, task=addr, cursor=cursor[:12], error="cursor_invalid")
        parent = mcp.call("task_add", a, type="milestone", parent=task, title="Destination", desc="Move destination",
                          author={"kind":"agent","agent":"writer","session":"move"})["id"]
        mcp.call("task_move", a, author={"kind":"owner"}, task=child, parent=parent)
        retained = mcp.call("task_read", a, task=child, cursor=event_field["cursor"])
        assert retained["text"] == "A" * len(retained["text"])

        filtered = root / "filtered"
        filtered.mkdir()
        support["invoke"](cli,filtered,"project", "add")
        blocked_ids=[]
        for i in range(57):
            blocked=i>=55
            row=mcp.call("task_add",filtered,type="task",author={"kind":"agent","agent":"writer","session":"filter"},
                     title="Planned blocked reference" if i==0 else f"Task {i}",desc="Review",
                     status="blocked" if blocked else "planned")
            if blocked:
                blocked_ids.append(row["id"])
        first=mcp.call("task_list",filtered,status="blocked",root=True,view="current",limit=1)
        assert len(first["items"]) == 1 and first["items"][0]["id"] in blocked_ids,first
        assert first["next_cursor"],first
        second=mcp.call("task_list",filtered,status="blocked",root=True,view="current",limit=1,cursor=first["next_cursor"])
        assert {row["id"] for row in first["items"] + second["items"]} == set(blocked_ids) and second["next_cursor"] is None,second
        mcp.call("task_list",filtered,status="planned",root=True,view="current",limit=1,cursor=first["next_cursor"],error="cursor_stale")
        mcp.call("task_list",filtered,status="bogus",error="invalid_argument")
        cli_rows=json.loads(support["invoke"](cli,filtered,"task","list","--status","blocked","--limit","5","--json"))
        assert [r["id"] for r in cli_rows["items"]] == [r["id"] for r in first["items"] + second["items"]]
        assert all(r["status"] == "blocked" for r in cli_rows["items"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="ori-cursor-") as tmp:
        check(str(Path(args.binary).resolve()), Path(tmp).resolve())
    print("Scoped pages, fields and moved historical event passed")
