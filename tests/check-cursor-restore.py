"""A committed branch and a restored branch can have the same path, IDs and counters."""
import argparse
from contextlib import ExitStack, closing
import json
import os
from pathlib import Path
import runpy
import sqlite3
import tempfile
import time


support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
Mcp, start, invoke = (support[name] for name in ("Mcp", "start", "invoke"))


def workspace(mcp, tool, *, stale=False, **args):
    response = mcp.send("tools/call", {"name": tool, "arguments": args})
    if stale:
        assert response.get("isError") and "cursor_stale" in str(response), response
        return
    assert not response.get("isError"), response
    return response.get("structuredContent") or json.loads(response["content"][0]["text"])


def backup(source, destination):
    with closing(sqlite3.connect(source)) as src, closing(sqlite3.connect(destination)) as dst:
        src.backup(dst)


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
            deadline = time.monotonic() + 20
            while True:
                page = api.call("search_query", project, **args, verbose=True)
                if not page["partial"]:
                    return page
                assert time.monotonic() < deadline, page
                time.sleep(.05)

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
    cases = [
        ("task_list", {}), ("timeline", {"task":task}),
        ("timeline", {"task":task, "descendants":True}),
        ("task_list", {"type":"task", "tree_context":True}),
        ("flow_list", {}), ("artifact_list", {"task": task}),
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
            api.call("artifact_add", project, author={"kind":"owner"}, task=task, name=f"e{n}", filename="e.bin", bytes_base64="YQ==")
            api.call("task_add", project, type="decision", parent=task, author={"kind":"agent","agent":"fixture","session":"setup"}, title=f"Policy {n}", options=["A", "B"])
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
        deadline = time.monotonic() + 20
        while True:
            page = api.call("search_query", project, verbose=True, text="A"*20, mode="exact", limit=10)
            pinned_source = next((hit for hit in page["items"]
                                  if hit["source_family"] == "entry" and hit["task_id"] == task), None)
            if pinned_source and not page["partial"]:
                break
            assert time.monotonic() < deadline, (task, bool(pinned_source), page["coverage"])
            time.sleep(.05)
        pages = [api.call(tool, project, **args, limit=1)["next_cursor"] for tool, args in cases]
        global_pages = {tool: workspace(api, tool, all=True, limit=1)["next_cursor"]
                        for tool in ("project_status", "task_list")}
        for (tool, args), cursor in zip(cases, pages):
            assert cursor, tool
            api.call(tool, project, **args, limit=1, cursor=cursor)
        for tool, cursor in global_pages.items():
            assert cursor, tool
            workspace(api, tool, all=True, limit=1, cursor=cursor)
        for c, _ in fields:
            assert set(api.call("task_read", project, task=task, cursor=c)["text"]) == {"A"}
    backup(root / "backup.db", db)
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        api = Mcp(cli)
        new_fields = branch(api, "B")
        restored_read=api.send("tools/call",{"name":"search_read","arguments":{"project":str(project),"offset":0,"hit":pinned_source["hit"]}})
        assert restored_read.get("isError") and any(reason in str(restored_read) for reason in ("conflict","not_found")), restored_read
        for (old, old_revision), (new, new_revision) in zip(fields, new_fields):
            assert old_revision == new_revision
            assert set(api.call("task_read", project, task=task, cursor=new)["text"]) == {"B"}
            api.call("task_read", project, task=task, cursor=old, error="cursor_stale")
        for (tool, args), cursor in zip(cases, pages):
            api.call(tool, project, **args, limit=1, cursor=cursor, error="cursor_stale")
        for tool, cursor in global_pages.items():
            workspace(api, tool, all=True, limit=1, cursor=cursor, stale=True)
        assert api.call("task_read", project, task=task, cursor=pinned)["text"] in "common" * 1500




if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    args = parser.parse_args()
    for case in (restored_while_index_lags, restored):
        with tempfile.TemporaryDirectory(prefix="ori-ledger-branch-") as tmp:
            case(str(Path(args.binary).resolve()), Path(tmp).resolve())
            print(f"{case.__name__} passed", flush=True)
