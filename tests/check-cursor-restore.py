"""A committed branch and a restored branch can have the same path, IDs and counters."""
import argparse
from contextlib import ExitStack, closing
import os
from pathlib import Path
import sqlite3
import tempfile


from support.search import until
from support.backup import backup
from support.daemon import start_daemon as start
from support.harness import Mcp, mcp_content, invoke


def workspace(mcp, tool, *, stale=False, **args):
    response = mcp.send("tools/call", {"name": tool, "arguments": args})
    if stale:
        assert response.get("isError") and mcp_content(response)["code"] == "cursor_stale", response
        return
    assert not response.get("isError"), response
    return mcp_content(response)


def restored_while_index_lags(binary, root):
    project = root / "project"
    project.mkdir()
    home = root / "home"
    db = project / ".ori/ledger.db"
    discarded = {"text": "abandoned witness", "mode": "exact", "limit": 1}
    replacement = {**discarded, "text": "restored witness"}
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        invoke(cli, project, "project", "add")
        api = Mcp(cli)
        task = api.add_task(project, "Fixture", "Before branching")
        backup(db, root / "backup.db")
        api.call("task_update", project, author={"kind":"owner"}, task=task, desc="abandoned witness abandoned witness")

        def ready(args):
            return until(lambda: api.call("search_query", project, **args, verbose=True),
                         lambda page: not page["partial"], timeout=20, interval=.05)

        indexed = ready(discarded)
        assert indexed["next_cursor"], indexed
        cursor = indexed["next_cursor"]
        # Keep the old corpus visible to readers while preventing the worker from rebuilding it.
        with closing(sqlite3.connect(home / "search/corpus.db")) as cache:
            cache.execute("BEGIN IMMEDIATE")
            api.add_task(project, "Unrelated task", "No matching passages")
            continued = api.call("search_query", project, **discarded, verbose=True, cursor=cursor)
            assert continued["items"] and continued["partial"], continued
            backup(root / "backup.db", db)
            api.call("task_update", project, author={"kind":"owner"}, task=task, desc="restored witness")
            api.call("search_query", project, **discarded, verbose=True, cursor=cursor,
                     error="cursor_stale")
            initial = api.call("search_query", project, **discarded, verbose=True)
            assert initial["partial"] and not initial["items"], initial
            coverage, = initial["coverage"]
            assert coverage["state"] == "indexing", coverage
            assert coverage["generation"] == coverage["indexed_generation"], coverage
        assert ready(replacement)["items"]
        assert not ready(discarded)["items"]


def restored(binary, root):
    project = root / "project"
    project.mkdir()
    db = project / ".ori/ledger.db"
    task = "PROJECT-T-1"
    filtered = [
        ("task_list", {"words": "progress witness"}),
        ("task_list", {"root": True, "attention": "in_progress_roots"}),
        ("flow_list", {"attention": "waiting"}),
    ]
    cases = [
        *filtered,
        ("task_list", {}), ("timeline", {"task":task}),
        ("timeline", {"task":task, "descendants":True}),
        ("task_list", {"type":"task", "tree_context":True}),
        ("flow_list", {}), ("artifact_list", {"task": task}),
        ("artifact_show", {"task": task, "name": "e0", "versions": True}),
        ("task_decisions", {"task": task}), ("task_history", {"task": task}),
        ("search_query", {"text":"BRANCH-01", "mode":"exact"}),
    ]
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        invoke(cli, project, "project", "add")
        api = Mcp(cli)
        for n in range(2):
            addr = api.add_task(project, "BRANCH-01", "A work item")
            if n == 0:
                assert addr == task
            api.call("task_note", project, task=addr, text="BRANCH-01 branch evidence",author={"kind":"owner"})
            api.call("flow_start", project, author={"kind":"owner"}, task=addr)
            added = api.call("artifact_add", project, author={"kind":"owner"}, task=task, name=f"e{n}", filename="e.bin", bytes_base64="YQ==")
            api.call("artifact_add", project, author={"kind":"owner"}, task=task, name=f"e{n}", filename="e.bin", bytes_base64="Yg==",
                     if_revision=added["revision"])
            api.call("task_add", project, type="decision", parent=task, author={"kind":"agent","agent":"fixture","session":"setup"}, title=f"Policy {n}", options=["A", "B"])
        for n in range(2):
            api.add_task(project, f"Progress witness {n}", "Working", status="in-progress")
            item = api.add_task(project, f"Waiting {n}", "Reply")
            api.call("flow_start", project, task=item, author={"kind":"owner"})
            api.call("flow_await", project, task=item, reason="Reply", wait_key=item, author={"kind":"owner"})
        pinned = api.call("task_log", project, task=task, text="common" * 1500, author={"kind":"owner"})["event"]["continuations"][0]["cursor"]
        backup(db, root / "backup.db")
        def branch(mcp, letter):
            mcp.call("task_update", project, author={"kind":"owner"}, task=task, title=letter * 20, desc=letter * 10000)
            mcp.call("flow_pause", project, author={"kind":"owner"}, task=task, checkpoint=letter * 10000)
            mcp.call("task_log", project, task=task, text=letter * 10000, author={"kind":"owner"})
            rec = mcp.call("task_show", project, task=task)
            flow = mcp.call("flow_status", project, task=task)
            event = mcp.call("task_history", project, task=task)["events"][0]
            return [(v["continuations"][0]["cursor"], v["revision"]) for v in (rec, flow, event)]
        fields = branch(api, "A")
        def indexed_entry(page):
            return next((hit for hit in page["items"]
                         if hit["source_family"] == "entry" and hit["task_id"] == task), None)
        page = until(lambda: api.call("search_query", project, verbose=True, text="A"*20, mode="exact", limit=10),
                     lambda page: indexed_entry(page) and not page["partial"], task, timeout=20, interval=.05)
        pinned_source = indexed_entry(page)
        pages = [api.call(tool, project, **args, limit=1)["next_cursor"] for tool, args in cases]
        workspace_cases = [*filtered, ("task_list", {"project_order":[]}),
                           ("task_decisions", {"project_order":[str(project)]}), ("project_status", {}), ("task_list", {}), ("flow_list", {}),
                           ("task_decisions", {"state": "open", "interleave": True})]
        global_pages = [workspace(api, tool, all=True, limit=1, **args)["next_cursor"] for tool, args in workspace_cases]
        for (tool, args), cursor in zip(cases, pages):
            assert cursor, tool
            api.call(tool, project, **args, limit=1, cursor=cursor)
        for (tool, args), cursor in zip(workspace_cases, global_pages):
            assert cursor, tool
            workspace(api, tool, all=True, limit=1, cursor=cursor, **args)
        for c, _ in fields:
            read = api.call("task_read", project, task=task, cursor=c, offset=13, limit=17)
            assert set(read["text"]) == {"A"}
            assert read["text"] == "A" * 17 and read["next_cursor"], read
    backup(root / "backup.db", db)
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        api = Mcp(cli)
        new_fields = branch(api, "B")
        restored_read=api.send("tools/call",{"name":"search_read","arguments":{"project":str(project),"offset":0,"hit":pinned_source["hit"]}})
        assert restored_read.get("isError") and mcp_content(restored_read)["code"] in ("conflict","not_found"), restored_read
        for (old, old_revision), (new, new_revision) in zip(fields, new_fields):
            assert old_revision == new_revision
            read = api.call("task_read", project, task=task, cursor=new, offset=13, limit=17)
            assert set(read["text"]) == {"B"}
            assert read["text"] == "B" * 17 and read["next_cursor"], read
            api.call("task_read", project, task=task, cursor=old, error="cursor_stale")
        for (tool, args), cursor in zip(cases, pages):
            api.call(tool, project, **args, limit=1, cursor=cursor, error="cursor_stale")
        for (tool, args), cursor in zip(workspace_cases, global_pages):
            workspace(api, tool, all=True, limit=1, cursor=cursor, stale=True, **args)
        retained = api.call("task_read", project, task=task, cursor=pinned, offset=13, limit=17)
        assert retained["text"] in "common" * 1500
        assert retained["text"] == ("common" * 1500)[13:30] and retained["next_cursor"], retained




if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    args = parser.parse_args()
    for case in (restored_while_index_lags, restored):
        with tempfile.TemporaryDirectory(prefix="ori-ledger-branch-") as tmp:
            case(str(Path(args.binary).resolve()), Path(tmp).resolve())
            print(f"{case.__name__} passed", flush=True)
