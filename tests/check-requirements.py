"""Verify imported requirements, root filters, continuation and search identity."""
from contextlib import ExitStack
import json
import os
from pathlib import Path
import sys
import tempfile

from support.paging import Chunks, Pages
from support.search import until
from support.static_snapshot import entry, write

from support.daemon import start_daemon as start
from support.harness import Mcp, invoke


def verify(binary, root):
    home = root / "home"
    projects = [root / name for name in ("alpha", "beta")]
    short = ["ShortProbe", "ShortProbe"]
    long = ["🌿" * 1200 + " EndProbe", "界"]
    entries = [
        entry("t", "Initial", requirements=short),
        entry("s", "ChildNeedle", type="sub_task", parent="t", requirements=long),
        entry("done", "HiddenChild", type="sub_task", parent="t", status="closed",
              requirements=["HiddenProbe"]),
        entry("other", "Other", requirements=[]),
    ]
    question = entry("q", "Which?", type="decision", parent="s", decision={"options":long})
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        mcp = Mcp(cli)
        for project in projects:
            project.mkdir()
            mcp.call("project_add", project, key="REQ")
            snapshot = write(project / "snapshot", entries + ([question] if project == projects[0] else []))
            invoke(cli, project, "project", "import", str(snapshot))

        def roots(text, **args):
            pages_seen = Pages(len(projects))
            rows = []
            params = dict(text=text, root=True, limit=1, **args)
            while True:
                page = mcp.send("tools/call", {"name": "task_list", "arguments": params})["structuredContent"]
                pages_seen.accept(page["items"], page["next_cursor"])
                rows.extend((item["project"], item["id"]) for item in page["items"])
                if not page["next_cursor"]:
                    return rows
                params["cursor"] = page["next_cursor"]

        expected = roots("Initial", all=True)
        assert len(expected) == 2 and set(expected) == {(str(project), "REQ-T-1") for project in projects}
        assert roots("REQ-s-2", all=True) == expected
        for text in ("childneedle", "ShortProbe", "EndProbe", "HiddenProbe"):
            assert roots(text, all=True) == roots(text, all=True, type="task") == expected, text
            assert roots(text, all=True, view="current") == ([] if text == "HiddenProbe" else expected)
            for project in projects:
                assert roots(text, project=str(project)) == [(str(project), "REQ-T-1")]
        assert roots("planned", all=True) == []
        assert roots("Initial", all=True, view="archived") == []
        for project in projects:
            mcp.call("task_note", project, task="REQ-S-2", text="Proof? [α].", author={"kind":"owner"})
        assert roots("? [Α].", all=True) == roots("? [Α].", all=True, type="task") == expected
        a, b = projects
        assert mcp.call("task_show", a, task="REQ-T-1")["requirements"] == short
        assert mcp.call("task_show", a, task="REQ-T-4")["requirements"] == []
        def options(project, decision):
            data = mcp.call("task_show", project, task=decision)
            assert data["options_total"] == len(long)
            assert data["free_response"] is False and data["options"] == []
            option, = [c for c in data["continuations"] if c["field"] == "/options"]
            text = ""
            cursor = option["cursor"]
            progress = Chunks(option)
            while cursor:
                page = mcp.call("task_read", project, task=decision, cursor=cursor)
                progress.accept(cursor, page)
                text += page["text"]
                cursor = page["next_cursor"]
            assert json.loads(text) == long
        options(a, "REQ-Q-5")
        plain = invoke(cli, a, "task", "show", "REQ-T-1")
        assert plain.count("ShortProbe") == 2
        task = "REQ-S-2"
        detail = mcp.call("task_show", a, task=task)
        part, = [c for c in detail["continuations"] if c["field"] == "/requirements"]
        plain = invoke(cli, a, "task", "show", task)
        assert "Continue /requirements" in plain and part["cursor"] in plain
        cursor, text = part["cursor"], ""
        progress = Chunks(part)
        while cursor:
            page = mcp.call("task_read", a, task=task, cursor=cursor, limit=99)
            progress.accept(cursor, page)
            text += page["text"]
            cursor = page["next_cursor"]
            assert page["eof"] == (cursor is None) and "next_offset" not in page
        assert json.loads(text) == long
        mcp.call("task_read", b, task=task, cursor=part["cursor"], error="cursor_stale")

        def search(project, task):
            for mode in ("exact", "ranked"):
                page = until(lambda: mcp.call("search_query", project, mode=mode, task=task,
                                              text="EndProbe", field=["requirements"], verbose=True),
                             lambda page: not page["partial"], interval=.05)
                hit, = page["items"]
                assert hit["field"] == "requirements" and hit["task_id"] == task
                assert hit["task"] == task and hit["project"] == str(project)
                for offset, limit in ((0, 1), (1, 100)):
                    mcp.call("search_read", project, hit=hit["hit"], offset=offset, limit=limit, error="invalid_argument")
                offset, text = 0, ""
                while offset is not None:
                    chunk = mcp.call("search_read", project, hit=hit["hit"], offset=offset, limit=301)
                    assert chunk["task_id"] == task and chunk["offset"] == offset
                    assert chunk["digest"] == hit["digest"] and chunk["revision"] == hit["revision"]
                    assert chunk["text"] and offset + len(chunk["text"].encode()) <= len(long[0].encode())
                    text += chunk["text"]
                    offset = chunk["next_offset"]
                    assert offset is None or offset == len(text.encode())
                    assert "next_cursor" not in chunk
                assert text == long[0] and chunk["total_bytes"] == len(text.encode())

            return hit["hit"]

        first = search(a, task)
        short_hits = mcp.call("search_query", a, mode="exact", text="ShortProbe", field=["requirements"])
        assert len(short_hits["items"]) == 2
        assert len({row["hit"] for row in short_hits["items"]}) == 2
        assert not mcp.call("search_query", a, mode="exact", text="ShortProbe", field=["note"])["items"]
        mcp.call("task_update", a, task=task, title="Edited", author={"kind":"owner"})
        mcp.call("task_read", a, task=task, cursor=part["cursor"], error="cursor_stale")
        mcp.call("search_read", a, hit=first, error="conflict")
        before = search(a, task)
        result = mcp.call("task_move", a, task=task, to_project=str(b), parent="REQ-T-4",
                          author={"kind":"owner"})
        moved = result["mapping"][0]["destination_id"]
        assert moved == "REQ-S-5"
        mcp.call("search_read", a, hit=before, error="not_found")
        options(b, "REQ-Q-6")
        transferred = search(b, moved)
    (home / "search.meta").unlink()
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        mcp = Mcp(cli)
        mcp.call("search_read", b, hit=transferred, error="cursor_invalid")
        search(b, moved)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        verify(str(Path(sys.argv[1]).resolve()), Path(tmp).resolve())
