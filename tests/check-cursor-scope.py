"""Resume public cursors against the same and different projects, owners, filters and fields."""
import argparse
import base64
import json
from contextlib import ExitStack
from itertools import permutations
import os
from pathlib import Path
import tempfile


from support.paging import Pages
from support.search import until
from support.daemon import start_daemon as start
from support.harness import Mcp, mcp_content, invoke


def token(scope, data):
    return base64.urlsafe_b64encode(json.dumps([scope, data]).encode()).decode().rstrip("=")


def check(binary, root):
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        mcp = Mcp(cli)
        a, b = root / "alpha", root / "beta"
        task = "CASE-T-1"
        child = "CASE-S-2"
        other = "CASE-T-3"
        fields = []
        for project, letter in [(a, "A"), (b, "B")]:
            project.mkdir()
            invoke(cli, project, "project", "add", "--key", "CASE")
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
                added = mcp.call("artifact_add", project, author={"kind":"owner"}, task=task, name=f"e{i}", filename="e.bin", bytes_base64="YQ==")
                mcp.call("artifact_add", project, author={"kind":"owner"}, task=task, name=f"e{i}", filename="e.bin", bytes_base64="Yg==",
                         if_revision=added["revision"])
                mcp.call("task_add", project, type="decision", parent=task, author={"kind":"agent","agent":"fixture","session":"setup"}, title=f"Policy {i}", options=["One", "Two"])

            for n in range(2):
                mcp.add_task(project, f"Progress witness {n}", "Working", status="in-progress")
                item = mcp.add_task(project, f"Waiting {n}", "Reply")
                mcp.call("flow_start", project, task=item, author={"kind":"owner"})
                mcp.call("flow_await", project, task=item, reason="Reply", wait_key=item, author={"kind":"owner"})

        for project in (a,b):
            until(lambda: mcp.call("search_query", project, text="CASE-01", mode="exact", limit=20),
                  lambda hits: len(hits["items"]) >= 2, interval=.05)

        def matches(**args):
            reply = mcp.send("tools/call", {"name": "search_query", "arguments": {
                "all": True, "text": "CASE-01", "mode": "exact", **args}})
            assert not reply.get("isError"), reply
            return reply["structuredContent"]
        hits = matches(limit=20)
        assert hits["next_cursor"] is None and len(hits["items"]) >= 4, hits
        full = matches(limit=len(hits["items"]))
        assert len(full["items"]) == len(hits["items"]) and full["next_cursor"] is None, full

        def listing(*flags):
            return json.loads(invoke(cli, a, "task", "list", *flags, "--json"))

        default = listing()
        assert default == listing("--exclude-decisions", "false")
        assert {r["title"] for r in default["items"] if r["type"] == "decision"} == {"Policy 0", "Policy 1"}
        projected = mcp.call("task_list", a, exclude_decisions=True)
        def parents(page):
            return [(row["id"], row["parent"]) for row in page["items"]]
        assert parents(listing("--exclude-decisions")) == parents(projected)
        assert parents(projected) == [(r["id"], r["parent"]) for r in default["items"] if r["type"] != "decision"]
        pages_seen = Pages(len(default["items"]))
        cursor = {}
        while True:
            page = mcp.call("task_list", a, limit=1, **cursor)
            pages_seen.accept(page["items"], page["next_cursor"])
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
            ("task_list", {"words": "progress witness"}, {"words": "progress"}),
            ("task_list", {"root": True, "attention": "in_progress_roots"}, {"root": True}),
            ("flow_list", {"attention": "waiting"}, {"state": "waiting"}),
            ("flow_list", {}, {"state": "closed"}),
            ("flow_list", {"state": "active"}, {}),
            ("artifact_list", {"task": task}, {"task": other}),
            ("artifact_show", {"task": task, "name": "e0", "versions": True}, {"task": task, "name": "e1", "versions": True}),
            ("task_decisions", {"task": task}, {"task": other}),
            ("task_history", {"task": task}, {"task": other}),
            ("recap", {"task": task}, {"task": other}),
            ("recap", {"task": task, "descendants": True}, {"task": task, "descendants": True, "event": ["log"]}),
            ("timeline", {"task": task}, {"task": other}),
            ("timeline", {"groups": ["decisions"]}, {"groups": ["lifecycle"]}),
            ("timeline", {"task": task, "descendants": True}, {"task": other, "descendants": True}),
            ("task_list", {"type": "task", "tree_context": True}, {"type": "sub_task", "tree_context": True}),
            ("search_query", {"text":"CASE-01","mode":"exact"}, {"text":"CASE-02","mode":"exact"}),
        ]
        for tool in ("task_list", "task_decisions"):
            args = {"all":True, "limit":1, "project_order":[str(b)]}
            first = mcp.send("tools/call", {"name":tool,"arguments":args})["structuredContent"]
            assert first["items"][0]["project"] == first["next_project"] == str(b)
            args.update(project_order=[str(a)], cursor=first["next_cursor"])
            stale = mcp.send("tools/call", {"name":tool,"arguments":args})
            assert stale["isError"] and mcp_content(stale)["code"] == "cursor_stale"
        for tool, filters, changed in cases:
            first = mcp.call(tool, a, **filters, limit=1)
            cursor = first["next_cursor"]
            assert cursor, (tool, first)
            mcp.call(tool, a, **filters, limit=1, cursor=cursor)
            mcp.call(tool, b, **filters, limit=1, cursor=cursor, error="cursor_stale")
            mcp.call(tool, a, **changed, limit=1, cursor=cursor, error="cursor_stale")
            if tool in ("task_history", "search_query") or (tool == "task_list" and not filters):
                scope, data = json.loads(base64.urlsafe_b64decode(cursor + "=="))
                if tool == "task_list":
                    del data["sort"]
                elif tool == "task_history":
                    del data["offset"]
                else:
                    data = []
                invalid = token(scope, data)
                mcp.call(tool, a, **filters, limit=1, cursor=invalid, error="cursor_invalid")
        status = mcp.call("project_status", a, limit=1)
        status_token = status["next_cursor"]
        mcp.call("project_status", a, limit=1, cursor=status_token)
        scope, data = json.loads(base64.urlsafe_b64decode(status_token + "=="))
        mcp.call("project_status", a, limit=1, cursor=token(scope, []), error="cursor_invalid")
        # These pairs share cursor structures and can receive identical query arguments.
        for tools, filters in [(("task_list", "task_history", "task_decisions", "artifact_list"), {"task":task}),
                               (("timeline", "recap"), {"task":task, "descendants":True})]:
            pages = {tool:mcp.call(tool, a, **filters, limit=1)["next_cursor"] for tool in tools}
            assert all(pages.values()), pages
            for src, target in permutations(tools, 2):
                error = mcp.call(target, a, **filters, limit=1, cursor=pages[src], error="cursor_stale")
                if target == "task_list":
                    assert error["message"] == "operation or project scope changed", error
                else:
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
            result = mcp.call("task_read", a, task=addr, cursor=cursor, offset=13, limit=17)
            assert result["text"] == "A" * 17 and result["next_cursor"], result
            assert result["text"] and set(result["text"]) == {"A"}, (cursor, result)
            mcp.call("task_read", b, task=addr, cursor=cursor, error="cursor_stale")
            wrong_owner = task if addr == other else other
            mcp.call("task_read", a, task=wrong_owner, cursor=cursor, error="cursor_stale")
            # A truncated token must not be accepted as a different field.
            mcp.call("task_read", a, task=addr, cursor=cursor[:12], error="cursor_invalid")
        desc = next(field for field in record["continuations"] if field["field"] == "/desc")
        first = mcp.call("task_read", a, task=child, cursor=desc["cursor"], limit=17)
        second = mcp.call("task_read", a, task=child, cursor=first["next_cursor"])
        assert first["text"] == second["text"] == "A" * 17
        scope, data = json.loads(base64.urlsafe_b64decode(desc["cursor"] + "=="))
        for bad in [[], True, 7, None, "malformed", *[dict(data, limit=n) for n in (0, 65537)],
                    *[{k:v for k,v in data.items() if k != key} for key in data]]:
            mcp.call("task_read", a, task=child, cursor=token(scope, bad), offset=0, error="cursor_invalid")
        parent = mcp.call("task_add", a, type="milestone", parent=task, title="Destination", desc="Move destination",
                          author={"kind":"agent","agent":"writer","session":"move"})["id"]
        mcp.call("task_move", a, author={"kind":"owner"}, task=child, parent=parent)
        retained = mcp.call("task_read", a, task=child, cursor=event_field["cursor"], offset=13, limit=17)
        assert retained["text"] == "A" * len(retained["text"])
        assert retained["text"] == "A" * 17 and retained["next_cursor"], retained

        filtered = root / "filtered"
        filtered.mkdir()
        invoke(cli,filtered,"project", "add")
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
        cli_rows=json.loads(invoke(cli,filtered,"task","list","--status","blocked","--limit","5","--json"))
        assert [r["id"] for r in cli_rows["items"]] == [r["id"] for r in first["items"] + second["items"]]
        assert all(r["status"] == "blocked" for r in cli_rows["items"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="ori-cursor-") as tmp:
        check(str(Path(args.binary).resolve()), Path(tmp).resolve())
    print("Scoped pages, fields and moved historical event passed")
