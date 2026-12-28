"""Exercise decision tasks through the CLI and Streamable HTTP MCP."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack
import json
import os
from pathlib import Path
import subprocess
import tempfile

from support.paging import Chunks, Pages
from support.backup import backup
from support.daemon import start_daemon as start
from support.harness import Mcp, invoke


def command(cli, project, operation, *flags):
    return json.loads(invoke(cli, project, "task", operation, *flags, "--json"))


def verify(binary, directory):
    a, b = directory / "alpha", directory / "beta"
    for project in (a, b):
        project.mkdir()
    home = directory / "registry"
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        for project in (a, b):
            invoke(cli, project, "project", "add", "--key", "QA")
        mcp = Mcp(cli)
        tools = {item["name"]: item for item in mcp.send("tools/list", {})["tools"]}
        assert not any(name.startswith("decision_") for name in tools)
        assert {"task_add", "task_show", "task_update", "task_answer", "task_reopen", "task_decisions"} <= tools.keys()
        assert tools["task_answer"]["inputSchema"]["required"] == ["project", "task", "answer", "author"]
        for retired in ("decision_add", "decision_update", "decision_answer", "decision_reopen", "decision_list"):
            result = subprocess.run([*cli, "mcp", "call", retired, json.dumps({"project": str(a), "request_key": "retired"})],
                                    cwd=a, capture_output=True, text=True, timeout=15)
            assert result.returncode and "not_found" in result.stderr, (retired, result.stderr)

        root = mcp.add_task(a, "Review release", "Track the release")
        child = mcp.add_task(a, "Review build", "Check its provenance", parent=root)
        args = ("--type", "decision", "--parent", child, "--title", "Which build should ship?",
                "--option", "Stable", "--option", "Beta", "--option", "Beta",
                "--author", "reviewer", "--session", "cli-s1", "--request-key", "ask-build")
        first = command(cli, a, "add", *args)
        q = first["id"]
        created = command(cli, a, "add", *args)
        assert q == "QA-Q-3" and created == first
        first = command(cli, a, "show", q)
        assert first["type"] == "decision" and first["parent"] == child
        assert first["title"] == "Which build should ship?" and first["options"] == ["Stable", "Beta", "Beta"]
        assert first["options_total"] == 3 and "asker" not in first and "answered_at" not in first
        assert first["author"] == {"kind":"agent","agent":"reviewer","session":"cli-s1"}
        assert not first["free_response"] and first["answer"] is None
        assert command(cli, a, "show", q) == mcp.call("task_show", a, task=q)
        assert "1. Stable (recommended)" in invoke(cli, a, "task", "show", q)
        brief, = mcp.call("task_decisions", a, task=child, direct=True)["items"]
        assert brief["id"] == q and brief["resolution"] == "open"
        assert "options" not in brief and not brief["desc_truncated"]
        assert (brief["option_previews"], brief["options_total"], brief["free_response"]) == (
            [{"label": label, "truncated": False} for label in ["Stable", "Beta", "Beta"]], 3, False)
        assert brief["desc"] == "" and all(brief[k] is None for k in ("answer", "reason", "answered_at"))
        assert not {"authority", "basis"}.intersection(brief)
        ordinary = mcp.call("task_show", a, task=child)
        assert ordinary.get("options") is None and ordinary.get("answer") is None

        def ask(title, **fields):
            return mcp.call("task_add", a, type="decision", title=title, author={"kind":"agent","agent":"test","session":"mcp-s1"}, **fields)

        second = ask("Which revision?", parent=root)
        third = ask("Who approved?", parent=child)
        second = mcp.call("task_show", a, task=second["id"])
        third = mcp.call("task_show", a, task=third["id"])
        assert second["free_response"] and third["free_response"] and second["options"] == []
        for invalid in ({"options": [""]}, {"options": ["A"], "free_response": True}, {"free_response": False}):
            ask("Invalid", error="invalid_argument", **invalid)
        mcp.call("task_add", a, type="task", title="No description", author={"kind":"agent","agent":"test","session":"s"})
        mcp.call("task_update", a, author={"kind":"owner"}, task=child, options=["No"], error="invalid_argument")
        mcp.call("task_answer", a, task=child, answer="No", author={"kind":"owner"}, reason="No question",
                 error="invalid_argument")
        def listing(**filters):
            return mcp.call("task_decisions", a, **filters)

        assert {row["id"] for row in listing(task=root)["items"]} == {q, second["id"], third["id"]}
        assert [row["id"] for row in listing(task=root, direct=True)["items"]] == [second["id"]]
        assert {row["id"] for row in command(cli, a, "decisions", child, "--open")["items"]} == {q, third["id"]}
        page = listing(limit=1)
        pages_seen = Pages(3)
        seen = set()
        while True:
            pages_seen.accept(page["items"], page["next_cursor"])
            item, = page["items"]
            assert item["id"] not in seen and len(seen) < 3
            seen.add(page["items"][0]["id"])
            if page["next_cursor"] is None:
                break
            page = listing(limit=1, cursor=page["next_cursor"])
        assert seen == {q, second["id"], third["id"]}
        long_option = "選択" * 1800
        long_row = mcp.call("task_update", a, author={"kind":"owner"}, task=third["id"], options=[long_option, "Other"])
        long_row = mcp.call("task_show", a, task=third["id"])
        field, = (p for p in long_row["continuations"] if p["field"] == "/options")
        chunks = []
        part = field["cursor"]
        progress = Chunks(field)
        while part is not None:
            result = mcp.call("task_read", a, task=third["id"], cursor=part)
            progress.accept(part, result)
            chunks.append(result["text"])
            part = result["next_cursor"]
        assert json.loads("".join(chunks)) == [long_option, "Other"]
        assert "Continue /options" in invoke(cli, a, "task", "show", third["id"])
        stale_cursor = listing(limit=1)["next_cursor"]

        updated = command(cli, a, "update", q, "--title", "Which tested build should ship?",
                          "--option", "A", "--option", "B", "--if-revision", str(first["revision"]))
        updated = command(cli, a, "show", q)
        assert updated["options"] == ["A", "B"] and updated["revision"] > first["revision"]
        listing(limit=1, cursor=stale_cursor, error="cursor_stale")
        answer = dict(task=q, answer="C", author={"kind":"owner"}, reason="Reviewed test report",
                      if_revision=updated["revision"], request_key="answer-build")
        resolved = command(cli, a, "answer", q, "C", "--reason", "Reviewed test report", "--if-revision", str(updated["revision"]),
                           "--request-key", "answer-build")
        assert resolved["status"] == "closed" and resolved["answer"] == "C"
        detail = mcp.call("task_show", a, task=q)
        assert (detail["answerer"], detail["reason"]) == ({"kind":"owner"}, "Reviewed test report")
        replayed = mcp.call("task_answer", a, **answer)
        assert replayed == resolved
        assert mcp.call("task_show", a, task=q)["title"] == updated["title"]
        answered, = listing(state="answered")["items"]
        answer_event = next(e for e in mcp.call("task_history", a, task=q)["events"] if e["type"] == "task_answer")
        assert answered["id"] == q and answered["answered_at"] == answer_event["recorded_at"]
        assert (answered["answer"], answered["reason"]) == ("C", "Reviewed test report")
        assert q not in [r["id"] for r in listing(state="open")["items"]]
        mcp.call("task_answer", a, **dict(answer, answer="B"), error="conflict")
        mcp.call("task_update", a, author={"kind":"owner"}, task=q, options=["A", "C"], error="conflict")
        mcp.call("task_reopen", a, task=q, author={"kind":"owner"}, reason="Reconsider", if_revision=first["revision"], error="conflict")
        reopened = command(cli, a, "reopen", q, "--reason", "New test report", "--if-revision", str(resolved["revision"]))
        reopened = mcp.call("task_show", a, task=q)
        assert reopened["status"] != "closed" and all(reopened[k] is None for k in ["answer", "answerer", "reason"])
        reopened_brief, = listing(task=q)["items"]
        assert all(reopened_brief[k] is None for k in ("answer", "reason", "answered_at"))
        assert "New test report" in json.dumps(mcp.call("task_history", a, task=q)["events"])
        for flags in (("--clear-options", "--option", "A"), ("--option", "A", "--clear-options"),
                      ("--free-response",)):
            result = subprocess.run([*cli, "task", "update", q, *flags], cwd=a, capture_output=True, text=True, timeout=15)
            assert result.returncode and ("unknown option" if len(flags)==1 else "choose --option") in result.stderr
        mcp.call("task_update", a, task=q, author={"kind":"owner"}, free_response=True, error="invalid_argument")
        command(cli, a, "update", q, "--title", "Check again")
        assert command(cli, a, "show", q)["options"] == ["A", "B"]
        changed = command(cli, a, "update", q, "--clear-options")
        changed = mcp.call("task_show", a, task=q)
        assert changed["free_response"] and changed["options"] == []
        before_answers = [e for e in mcp.call("task_history", a, task=q)["events"] if e["type"] == "task_answer"]
        def answer_once(label):
            return mcp.send("tools/call", {"name": "task_answer", "arguments": {
                "project": str(a), "task": q, "answer": label, "author": {"kind":"owner"}, "reason": "Race",
                "if_revision": changed["revision"]}})
        with ThreadPoolExecutor(max_workers=2) as pool:
            results = list(pool.map(answer_once, ["First", "Second"]))
        assert sorted(bool(r.get("isError")) for r in results) == [False, True]
        final = mcp.call("task_show", a, task=q)
        assert final["status"] == "closed" and final["answer"] in ("First", "Second")
        for label, reply in zip(("First", "Second"), results):
            if reply.get("isError"):
                assert reply["structuredContent"]["code"] == "conflict", reply
            else:
                assert reply["structuredContent"]["answer"] == final["answer"] == label
        answers = [e for e in mcp.call("task_history", a, task=q)["events"] if e["type"] == "task_answer"]
        assert answers[1:] == before_answers and answers[0]["answer"] == final["answer"]
        assert {"C", final["answer"]} <= {event.get("answer") for event in mcp.call("task_history",a,task=q)["events"]}
        latest = next(e for e in mcp.call("task_history", a, task=q)["events"] if e["type"] == "task_answer")
        final_brief, = listing(task=q)["items"]
        assert command(cli, a, "show", q)["answered_at"] == latest["recorded_at"]
        assert final_brief["answered_at"] == latest["recorded_at"] > answer_event["recorded_at"]
        assert final_brief["answer"] == final["answer"] and final_brief["free_response"]

        for title in ("Independent owner", "Independent child"):
            mcp.add_task(b, title, title)
        other = command(cli, b, "add", "--type", "decision", "--title", "Other question",
                        "--author", "other", "--session", "other")
        assert other["id"] == q and mcp.call("task_show", b, task=q)["answer"] is None
        assert [r["id"] for r in mcp.call("task_decisions", b, state="open")["items"]] == [q]
        assert mcp.call("task_show", a, task=q)["answer"] == final["answer"]
        search = json.loads(invoke(cli, a, "task", "decisions", "--all", "--text", "Other question", "--open", "--json"))
        assert [(row["project"], row["id"]) for row in search["items"]] == [(str(b), q)]
        readable = invoke(cli, a, "task", "decisions", "--all", "--text", "Other question", "--open")
        assert str(b) in readable and q in readable and "Other question" in readable
        mcp.call("task_move", a, author={"kind":"owner"}, task=q, parent=root)
        assert q in [row["id"] for row in listing(task=root, direct=True)["items"]]
        assert q not in [row["id"] for row in listing(task=child)["items"]]
        mcp.call("task_archive", a, task=root, reason="Release", archive_disposition="cancelled", author={"kind":"owner"})
        assert not listing(state="open")["items"]
        assert mcp.call("task_show", a, task=q)["answer"] == final["answer"]

        restored = directory / "relocated"
        base = restored / ".ori"
        base.mkdir(parents=True)
        backup(a / ".ori/ledger.db", base / "ledger.db")
        invoke(cli, restored, "project", "add")
        copy = mcp.call("task_show", restored, task=q)
        assert (copy["id"], copy["parent"], copy["title"], copy["answer"], copy["revision"]) == (
            q, root, final["title"], final["answer"], mcp.call("task_show", a, task=q)["revision"])




if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("ori", type=Path)
    options = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="ori-decisions-") as tmp:
        binary = str(options.ori.resolve(strict=True))
        directory = Path(tmp).resolve()
        verify(binary, directory)
    print("Verified decision tasks, answer attribution, scoped queues, conditional writes, history, archive and restore.")
