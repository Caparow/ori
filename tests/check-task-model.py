"""Exercise task identity, hierarchy and authorship through the CLI and HTTP MCP."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
import argparse
import json
import os
from pathlib import Path
import tempfile


from support.paging import Pages
from support.daemon import start_daemon as start
from support.harness import ids_after_move, Mcp, invoke


def run(binary, root):
    project, other = root / "primary", root / "secondary"
    project.mkdir()
    other.mkdir()
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        mcp = Mcp(cli)
        for path in (project, other):
            invoke(cli, path, "project", "add", "--key", "ORI")

        def command(path, *args):
            return json.loads(invoke(cli, path, "task", *args, "--json"))

        def create(path, kind, title, *extra):
            return command(path, "add", "--type", kind, "--title", title, "--desc", title,
                           "--author", "executor", "--session", "run-1", *extra)

        milestone = create(project, "milestone", "Release")
        task = create(project, "task", "Build", "--parent", milestone["id"])
        defect = create(project, "defect", "Retry", "--parent", task["id"],
                        "--request-key", "create-defect")
        assert [entry["id"] for entry in (milestone, task, defect)] == [
            "ORI-M-1", "ORI-T-2", "ORI-D-3"]
        assert defect["parent"] == task["id"]
        assert command(project, "show", defect["id"])["author"] == {"kind":"agent","agent":"executor","session":"run-1"}
        created = create(project, "defect", "Retry", "--parent", task["id"],
                      "--request-key", "create-defect")
        assert created["id"] == defect["id"]
        created = create(other, "milestone", "Independent")
        assert created["id"] == milestone["id"]
        assert command(other, "show", milestone["id"])["title"] == "Independent"

        owner = {"kind": "owner"}
        before = command(project, "show", task["id"])
        events = command(project, "history", task["id"])
        generation = mcp.call("project_status", project)["generation"]
        for field, value in (("severity", "high"), ("blocking", False), ("finding_status", "Open"),
                             ("evidence", "Refused proof"), ("artifact", "missing"), ("affected", task["id"])):
            for operation, args in (("task_add", dict(type="task", title="Refused task")),
                                    ("task_update", dict(task=task["id"]))):
                refusal = mcp.call(operation, project, author=owner, error="invalid_argument",
                                   **args, **{field: value})
                assert "requires a finding" in refusal["message"], refusal
        assert mcp.call("project_status", project)["generation"] == generation
        assert command(project, "show", task["id"]) == before
        assert command(project, "history", task["id"]) == events
        assert mcp.call("task_list", project, text="Refused task")["items"] == []
        for field, value in (("severity", "high"), ("blocking", False), ("finding_status", "Open"),
                             ("evidence", "Observed"), ("affected", task["id"])):
            mcp.call("task_update", project, task=defect["id"], author=owner, **{field: value})
            assert command(project, "show", defect["id"])[field] == value
        agent = {"kind": "agent", "agent": "reviewer", "session": "run-2"}
        second_session = {"kind": "agent", "agent": "reviewer", "session": "run-3"}
        for author, key in [(owner, "brief"), (agent, "review"), (agent, "review"),
                            (second_session, "follow-up")]:
            mcp.call("task_note", project, task=defect["id"], text="Retry after restart",
                     author=author, request_key=key)
        notes = command(project, "show", defect["id"])["notes"]
        assert [(n["text"], n["author"]) for n in notes] == [
            ("Retry after restart", owner), ("Retry after restart", agent),
            ("Retry after restart", second_session)]
        mcp.call("task_note", project, task=defect["id"], text="Invalid attribution",
                 author={"kind": "agent", "agent": "reviewer", "session": " "}, error="invalid_argument")
        assert command(project, "show", defect["id"])["notes"] == notes
        assert command(project, "show", task["id"])["notes"] == []
        decision = mcp.call("task_add", project, type="decision", parent=defect["id"], author={"kind":"agent","agent":"fixture","session":"setup"},
                            title="Retry once?", options=["Yes", "No"])
        assert decision["parent"] == defect["id"]
        assert mcp.call("task_decisions", project, task=task["id"], direct=True)["items"] == []
        mcp.call("task_answer", project, task=task["id"],
                 answer="Yes", author=owner, reason="Requested", error="invalid_argument")
        mcp.call("task_move", project, author={"kind":"owner"}, task=defect["id"], parent=milestone["id"])
        matches = mcp.call("task_list", project, text=defect["id"], tree_context=True)["items"]
        assert [row["id"] for row in matches] == [milestone["id"], defect["id"]]
        assert all(row["context"] == (row["id"] != defect["id"]) for row in matches) and matches
        children = mcp.call("task_list", project, parent=milestone["id"])["items"]
        assert len(children) == 2
        assert {child["id"] for child in children} == {task["id"], defect["id"]}
        assert mcp.call("task_show", project, task=decision["id"])["title"] == "Retry once?"

        choice = create(project, "decision", "Which database?", "--parent", milestone["id"],
                        "--option", "SQLite", "--option", "Other")
        assert choice["id"] == "ORI-Q-5"
        mcp.call("task_answer", project, task=choice["id"], answer="SQLite",
                 author=owner, reason="Selected option")
        source = choice["id"]
        target, peer = task["id"], defect["id"]
        def edges(owner, **page):
            return mcp.call("task_links", project, task=owner, **page)

        def triples(items):
            keys = {(r["edge"]["source"], r["edge"]["relation"], r["edge"]["target"]) for r in items}

            assert len(keys) == len(items), items
            return keys

        flags = ["--blocks", target, peer, target,
                 "--request-key", "block-both"]
        saved = command(project, "link", source, *flags)
        blocked = {(source, "block", target), (source, "block", peer)}
        assert {(r["source"], r["relation"], r["target"]) for r in saved["items"]} == blocked and len(saved["items"]) == 2
        replayed = command(project, "link", source, *flags)
        assert replayed == saved
        assert triples(command(project, "links", target)["items"]) == {(source, "block", target)}
        assert command(project, "show", target)["status"] == task["status"]
        mcp.call("task_link", project, author={"kind":"owner"}, task=source, targets=[target], relation="duplicate")
        mcp.call("task_link", project, author={"kind":"owner"}, task=target, targets=[source], relation="relate")
        mcp.call("task_link", project, author={"kind":"owner"}, task=source, targets=[target], relation="relate")
        pages_seen = Pages(4)
        seen = []
        page = edges(source, limit=1)
        while True:
            pages_seen.accept(page["items"], page["next_cursor"])
            seen.extend(page["items"])
            if page["next_cursor"] is None:
                break
            page = edges(source, cursor=page["next_cursor"], limit=1)
        assert all(row["peer"]["id"] in {target, peer} and row["peer"]["title"] for row in seen)
        assert len(seen) == 4 and blocked <= triples(seen)
        assert triples(seen) == blocked | {(source, "duplicate", target), (target, "relate", source)}
        for row in seen:
            edge = row["edge"]
            assert row["peer"]["id"] == (edge["target"] if edge["source"] == source else edge["source"])
        assert sum(r["edge"]["relation"] == "relate" for r in edges(target)["items"]) == 1
        mcp.call("task_link", project, author={"kind":"owner"}, task=peer, targets=[target, "ORI-T-99999"], relation="duplicate",
                 error="not_found")
        assert triples(edges(peer)["items"]) == {(source, "block", peer)}
        mcp.call("task_unlink", project, author={"kind":"owner"}, task=source, targets=[target, "ORI-T-99999"], relation="block",
                 error="not_found")
        unlinked = command(project, "unlink", source, "--blocks", target)
        assert unlinked["items"]
        assert {r["edge"]["relation"] for r in edges(target)["items"]} == {"duplicate", "relate"}
        assert triples(edges(peer)["items"]) == {(source, "block", peer)}
        mcp.call("task_unlink", project, author={"kind":"owner"}, task=source, targets=[target], relation="relate")
        assert triples(edges(target)["items"]) == {(source, "duplicate", target)}
        mcp.call("task_move", project, author={"kind":"owner"}, task=source, to_project=str(other), error="conflict")
        assert triples(edges(source)["items"]) == {(source, "block", peer), (source, "duplicate", target)}
        assert mcp.call("task_links", other, task=milestone["id"])["items"] == []

        kinds = ["task", "defect", "milestone", "pull_request", "sub_task", "backlog_item", "decision"]
        with ThreadPoolExecutor(max_workers=len(kinds)) as pool:
            added = list(pool.map(lambda kind: create(project, kind, "Concurrent " + kind), kinds))
        assert sorted(int(row["id"].rsplit("-", 1)[1]) for row in added) == list(range(6, 13))

    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", os.environ)
        mcp = Mcp(cli)
        restored = mcp.call("task_show", project, task=defect["id"])
        assert restored["notes"] == notes and restored["parent"] == milestone["id"]
        assert triples(mcp.call("task_links", project, task=source)["items"]) == {
            (source, "block", peer), (source, "duplicate", target)}
        mcp.call("task_link", project, author={"kind":"owner"}, task=peer, targets=[target], relation="relate")
        move = dict(task=milestone["id"], to_project=str(other), request_key="linked-branch")
        receipt = mcp.call("task_move", project, author={"kind":"owner"}, **move)
        move_reply = mcp.call("task_move", project, author={"kind":"owner"}, **move)
        assert move_reply == receipt
        mapping = ids_after_move(receipt, project, other)
        assert set(mapping) == {milestone["id"], task["id"], defect["id"], decision["id"], choice["id"]}
        assert triples(mcp.call("task_links", other, task=mapping[source])["items"]) == {
            (mapping[source], "block", mapping[peer]), (mapping[source], "duplicate", mapping[target])}
        relations = mcp.call("task_links", other, task=mapping[peer])["items"]
        related, = [r["edge"] for r in relations if r["edge"]["relation"] == "relate"]
        assert {related["source"], related["target"]} == {mapping[peer], mapping[target]}
        moved_question = mcp.call("task_show", other, task=mapping[source])
        assert moved_question["answer"] == "SQLite"

        long_key_project = root / "long-key"
        long_key_project.mkdir()
        invoke(cli, long_key_project, "project", "add", "--key", "K" * 1200)
        hub, *targets = [mcp.add_task(long_key_project, "Task", "Check link pagination")
                         for _ in range(33)]
        mcp.call("task_link", long_key_project, author={"kind":"owner"}, task=hub, targets=targets, relation="block")
        page = mcp.call("task_links", long_key_project, task=hub, limit=200)
        pages_seen = Pages(len(targets))
        returned = []
        while True:
            assert len(json.dumps(page, separators=(",", ":")).encode()) <= 65536
            pages_seen.accept(page["items"], page["next_cursor"])
            returned.extend(r["edge"]["target"] for r in page["items"])
            if page["next_cursor"] is None:
                break
            page = mcp.call("task_links", long_key_project, task=hub, limit=200, cursor=page["next_cursor"])
        assert returned == targets

        wide = root / "wide"
        wide.mkdir()
        key = "W" * 4096
        invoke(cli, wide, "project", "add", "--key", key)
        parent = mcp.add_task(wide, "Parent", "Parent")
        child = mcp.add_task(wide, "Child", "Child", parent=parent)
        finding = mcp.add_task(wide, "Finding", "Finding", kind="defect", affected=child)
        assert parent == key + "-T-1" and child == key + "-T-2"
        owner = {"kind":"owner"}
        mcp.call("task_link", wide, author=owner, task=parent, targets=[child, finding], relation="block")
        mcp.call("flow_start", wide, task=parent, author=owner)
        wait = "αβγ" * 2000
        mcp.call("flow_await", wide, task=parent, author=owner, wait_key=wait, reason="Reply")
        items = mcp.call("task_list", wide)["items"]
        rows = {item["id"]:item for item in items}
        assert set(rows) == {parent, child, finding}
        assert rows[child]["parent"] == parent and rows[finding]["affected"] == child
        assert mcp.call("task_show", wide, task=child)["parent"] == parent
        fields = {field["field"]:field["cursor"] for field in rows[parent]["continuations"]}
        assert set(fields) == {"/wait_key", "/blocks"}
        for field, expected in [("/wait_key", wait), ("/blocks", [child, finding])]:
            page = mcp.call("task_read", wide, task=parent, cursor=fields[field], offset=0, limit=731)
            text = page["text"]
            for _ in range(32):
                if page["eof"]:
                    break
                page = mcp.call("task_read", wide, task=parent, cursor=page["next_cursor"])
                text += page["text"]
            assert page["eof"] and (json.loads(text) if field == "/blocks" else text) == expected
        mcp.call("flow_resume", wide, task=parent, wait_key=wait, answer="Go", author=owner)
        mcp.call("task_read", wide, task=parent, cursor=fields["/wait_key"], error="cursor_stale")
    print("Verified generated IDs, project isolation, child moves, attributed notes, "
          "decision ownership, concurrent allocation and restart.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temporary:
        binary, root = str(args.binary.resolve()), Path(temporary).resolve()
        run(binary, root)
