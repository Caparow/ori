"""Exercise task identity, hierarchy and authorship through the CLI and HTTP MCP."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
import argparse
import json
import os
from pathlib import Path
import runpy
import tempfile


support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))


def run(binary, root):
    project, other = root / "primary", root / "secondary"
    project.mkdir()
    other.mkdir()
    with ExitStack() as stack:
        cli = support["start"](stack, binary, root / "home", os.environ)
        mcp = support["Mcp"](cli)
        for path in (project, other):
            support["invoke"](cli, path, "project", "add", "--key", "ORI")

        def command(path, *args):
            return json.loads(support["invoke"](cli, path, "task", *args, "--json"))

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
        assert create(project, "defect", "Retry", "--parent", task["id"],
                      "--request-key", "create-defect")["id"] == defect["id"]
        assert create(other, "milestone", "Independent")["id"] == milestone["id"]
        assert command(other, "show", milestone["id"])["title"] == "Independent"

        owner = {"kind": "owner"}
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
        children = mcp.call("task_list", project, parent=milestone["id"])["items"]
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
            return {(r["source"], r["relation"], r["target"]) for r in items}

        flags = ["--blocks", target, peer, target,
                 "--request-key", "block-both"]
        saved = command(project, "link", source, *flags)
        blocked = {(source, "block", target), (source, "block", peer)}
        assert triples(saved["items"]) == blocked and len(saved["items"]) == 2
        assert command(project, "link", source, *flags) == saved
        assert triples(command(project, "links", target)["items"]) == {(source, "block", target)}
        assert command(project, "show", target)["status"] == task["status"]
        mcp.call("task_link", project, author={"kind":"owner"}, task=source, targets=[target], relation="duplicate")
        mcp.call("task_link", project, author={"kind":"owner"}, task=target, targets=[source], relation="relate")
        mcp.call("task_link", project, author={"kind":"owner"}, task=source, targets=[target], relation="relate")
        seen = []
        page = edges(source, limit=1)
        while True:
            seen.extend(page["items"])
            if page["next_cursor"] is None:
                break
            page = edges(source, cursor=page["next_cursor"], limit=1)
        assert len(seen) == 4 and blocked <= triples(seen)
        assert sum(r["relation"] == "relate" for r in edges(target)["items"]) == 1
        mcp.call("task_link", project, author={"kind":"owner"}, task=peer, targets=[target, "ORI-T-99999"], relation="duplicate",
                 error="not_found")
        assert triples(edges(peer)["items"]) == {(source, "block", peer)}
        mcp.call("task_unlink", project, author={"kind":"owner"}, task=source, targets=[target, "ORI-T-99999"], relation="block",
                 error="not_found")
        assert command(project, "unlink", source, "--blocks", target)["items"]
        assert {r["relation"] for r in edges(target)["items"]} == {"duplicate", "relate"}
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
        cli = support["start"](stack, binary, root / "home", os.environ)
        mcp = support["Mcp"](cli)
        restored = mcp.call("task_show", project, task=defect["id"])
        assert restored["notes"] == notes and restored["parent"] == milestone["id"]
        assert triples(mcp.call("task_links", project, task=source)["items"]) == {
            (source, "block", peer), (source, "duplicate", target)}
        mcp.call("task_link", project, author={"kind":"owner"}, task=peer, targets=[target], relation="relate")
        move = dict(task=milestone["id"], to_project=str(other), request_key="linked-branch")
        receipt = mcp.call("task_move", project, author={"kind":"owner"}, **move)
        assert mcp.call("task_move", project, author={"kind":"owner"}, **move) == receipt
        mapping = {r["source_id"]: r["destination_id"] for r in receipt["mapping"]}
        assert triples(mcp.call("task_links", other, task=mapping[source])["items"]) == {
            (mapping[source], "block", mapping[peer]), (mapping[source], "duplicate", mapping[target])}
        relations = mcp.call("task_links", other, task=mapping[peer])["items"]
        related, = [r for r in relations if r["relation"] == "relate"]
        assert {related["source"], related["target"]} == {mapping[peer], mapping[target]}
        moved_question = mcp.call("task_show", other, task=mapping[source])
        assert moved_question["answer"] == "SQLite"

        long_key_project = root / "long-key"
        long_key_project.mkdir()
        support["invoke"](cli, long_key_project, "project", "add", "--key", "K" * 1200)
        hub, *targets = [mcp.add_task(long_key_project, "Task", "Check link pagination")
                         for _ in range(33)]
        mcp.call("task_link", long_key_project, author={"kind":"owner"}, task=hub, targets=targets, relation="block")
        page = mcp.call("task_links", long_key_project, task=hub, limit=200)
        returned = []
        while True:
            assert len(json.dumps(page, separators=(",", ":")).encode()) <= 65536
            returned.extend(r["target"] for r in page["items"])
            if page["next_cursor"] is None:
                break
            page = mcp.call("task_links", long_key_project, task=hub, limit=200, cursor=page["next_cursor"])
        assert returned == targets
    print("Verified generated IDs, project isolation, child moves, attributed notes, "
          "decision ownership, concurrent allocation and restart.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as temporary:
        binary, root = str(args.binary.resolve()), Path(temporary).resolve()
        run(binary, root)
