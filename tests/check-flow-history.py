"""Ownership and recovery of imported passes; bounded, retrievable public history."""
import argparse
import subprocess
from contextlib import ExitStack
import json
import re
import os
from pathlib import Path
from support.paging import Chunks, Pages
from support.static_snapshot import entry, write
from support import terminal as tui
import tempfile


from support.daemon import start_daemon as start
from support.harness import Mcp, invoke
TRANSITIONS = ["flow_start", "flow_pause", "flow_await", "flow_resume", "flow_close"]


def newest_transitions(call, tasks):
    def recorded_at(task):
        return call("timeline", task=task, event=TRANSITIONS)["items"][0]["recorded_at"]
    # Stable sorting preserves task creation order for simultaneous transitions.
    return sorted(tasks, key=recorded_at, reverse=True)


def flow_pages(maximum, fetch):
    pages_seen = Pages(maximum)
    ids, cursor, pages = [], None, 0
    while True:
        page = fetch(cursor)
        pages_seen.accept(page["items"], page["next_cursor"])
        assert page["unavailable"] == []
        pages += 1
        ids += [row["task_id"] for row in page["items"]]
        cursor = page["next_cursor"]
        if cursor is None:
            return ids, pages


def tui_flows(binary, temp, stack, port, project, ready, expected, titles):
    terminal = tui.Terminal(stack, temp, binary, port)
    terminal.resize(80, 24)
    terminal.launch(project=project)
    terminal.wait(ready)
    terminal.keys("5")
    terminal.wait_row("▌", expected[0], titles[expected[0]])
    terminal.keys("v", "v")
    terminal.wait("No flows in this state.")
    terminal.keys("v")
    terminal.wait_row("▌", expected[0], titles[expected[0]])
    terminal.keys("v")
    terminal.wait("No flows in this state.")
    terminal.keys("v")
    terminal.wait_row("▌", expected[0], titles[expected[0]])
    header = terminal.wait_row("5 Flows", "All")
    assert "All flows" not in header and "ALL FLOWS" not in header, header
    assert f"All {len(expected)}" in header, header
    footer = lambda s: s.splitlines()[-1]
    screen = terminal.ready("5 Flows", "] load more")
    first = loaded = int(re.search(r"\d+/(\d+)\+", footer(screen)).group(1))
    assert first < len(expected), screen
    terminal.keys("End")
    terminal.wait_row("▌", "Load more")
    terminal.keys("Enter")
    while True:
        previous = loaded
        screen = terminal.frame(lambda s: (found := re.search(r"\d+/(\d+)", footer(s))) is not None
                                and int(found.group(1)) > previous, "Next flow page not loaded")
        loaded = int(re.search(r"\d+/(\d+)", footer(screen)).group(1))
        assert loaded <= len(expected), screen
        if not re.search(r"\d+/\d+\+", footer(screen)):
            break
        terminal.keys("]")
    assert loaded == len(expected) and "load more" not in footer(screen), screen
    for key, task in (("Home", expected[0]), ("End", expected[-1])):
        title = titles[task]
        terminal.keys(key)
        terminal.wait_row("▌", task, title, "◇ Paused")
        screen = terminal.ready(title)
        assert screen and f"FLOW · {task}" in terminal.screen(), terminal.screen()
        tui.check_capture(terminal.screen(), {"known": {"eventIds": [], "sha256": [], "sessions": []}}, 80)


def verify(binary, temp, case):
    project = temp / "project"
    project.mkdir()
    with ExitStack() as stack:
        cli = start(stack, binary, temp / "home", os.environ)
        mcp = Mcp(cli)
        def call(tool, **args):
            return mcp.call(tool, project, **args)
        def add(kind, title, parent=None, target=project):
            return mcp.call("task_add", target, type=kind, title=title, desc=title,
                            author={"kind":"agent","agent":"test","session":"flow"}, **({"parent": parent} if parent else {}))["id"]
        if case == "conflict":
            directory = project / "snapshot"
            rows = [entry("release","Interrupted import"),
                    dict(record="flow",owner="release",state="running"),
                    dict(record="budget",owner="release",initial=0,used=2,cap=4),
                    dict(record="pass",owner="release",key="pending",round=1,assignment="Review")]
            write(directory,rows)
            invoke(cli, project, "project","add")
            result = subprocess.run([*cli,"project","import",directory],cwd=project,capture_output=True,text=True,timeout=15)
            assert result.returncode and "line 4, budget.used: total disagrees with passes" in result.stderr, result
            assert not call("task_list")["items"]
            rows[2]["used"]=1
            write(directory,rows)
            invoke(cli,project,"project","import",directory)
            root = call("task_list", root=True)["items"][0]["id"]
            status = call("flow_status",task=root)
            assert [r["key"] for r in status["open_passes"]] == ["pending"], status
            finish_reply = call("flow_pass_finish", author={"kind":"owner"}, task=root, key="pending",outcome="Done")
            assert finish_reply["used"] == 1
            return
        invoke(cli, project, "project", "add")
        root = add("task","Check flow history")
        sub = add("sub_task","Check exact owner",root)
        if case == "scope":
            other = temp / "other"
            other.mkdir()
            invoke(cli, other, "project", "add","--key","PROJECT")
            created = add("task","Check flow history",target=other)
            assert created == root
            created = add("sub_task","Check exact owner",root,target=other)
            assert created == sub
            for owner in (project, other):
                mcp.call("task_log", owner, task=root, text="retained " + "X" * 9000, author={"kind":"owner"})
            page = call("task_history", task=root, limit=1)
            mcp.call("task_history", other, task=root, cursor=page["next_cursor"], error="cursor_stale")
            next_page = call("task_history", task=root, limit=1, cursor=page["next_cursor"])
            assert next_page["events"][0]["id"] < page["events"][0]["id"]
            field = page["events"][0]["continuations"][0]["cursor"]
            mcp.call("task_read", other, task=root, cursor=field, error="cursor_stale")
        if case == "identity":
            token = call("flow_status", task=sub)["revision"]
            assert token > 0, token
            call("task_log", task=root, text="unrelated", author={"kind":"owner"})
            assert call("flow_status", task=sub)["revision"] == token
            parent = add("milestone","Move destination",root)
            moved = call("task_move", author={"kind":"owner"}, task=sub, parent=parent)["id"]
            assert moved == sub
            replacement = add("sub_task","Replacement owner",root)
            call("flow_start", author={"kind":"owner"}, task=replacement, if_revision=token, error="conflict")
            assert call("flow_status", task=moved)["revision"] == token
            call("flow_start", author={"kind":"owner"}, task=root)
            closed = call("flow_close", author={"kind":"owner"}, task=root, outcome="verified")["revision"]
            call("task_archive", task=root, archive_disposition="cancelled", author={"kind":"owner"})
            call("task_reopen", task=root, next="Review again", reason="New information", author={"kind":"owner"})
            reopened = call("flow_status", task=root)
            assert reopened["revision"] > closed and reopened["state"] == "absent"
            call("flow_start", author={"kind":"owner"}, task=root, if_revision=closed, error="conflict")
            call("flow_start", author={"kind":"owner"}, task=root, if_revision=reopened["revision"])
        if case == "passes":
            assert "Budget: not adopted" in invoke(cli,project,"flow","status",sub)
            deadline = "2038-01-01T00:00:00Z"
            args = dict(task=root,author={"kind":"owner"},used=1,cap=2,deadline=deadline)
            call("flow_budget_adopt", **dict(args,task=sub), error="invalid_argument")
            call("flow_budget_adopt", **dict(args,deadline="2038-01-01T00:00:00.1Z"), error="invalid_argument")
            adopted = call("flow_budget_adopt", **args)
            replayed = call("flow_budget_adopt", **args)
            assert replayed["revision"] == adopted["revision"]
            call("flow_budget_adopt", **dict(args,cap=3), error="conflict")
            for target in (root,sub):
                lines = invoke(cli,project,"flow","status",target).splitlines()
                assert {"Adopted: 1","Used: 1","Cap: 2","Deadline: "+deadline,
                        f"Budget revision: {adopted['revision']}"} <= set(lines), lines
            other = add("task","Independent budget")
            for task, owner in [(root, sub),(other, other)]:
                call("flow_start", author={"kind":"owner"}, task=owner)
                if task == other:
                    call("flow_budget_adopt", author={"kind":"owner"}, task=task, used=0)
                    assert "Cap: unlimited" in invoke(cli,project,"flow","status",task)
                call("flow_pass_reserve", author={"kind":"owner"}, task=owner, key="check", assignment="Inspect")
            call("flow_pass_finish", author={"kind":"owner"}, task=root, key="check", outcome="Done", error="conflict")
            current = call("flow_status", task=sub)
            assert current["open_passes"][0]["key"] == "check"
            assert current["budget"] == call("flow_status", task=root)["budget"] == {
                "adopted":1, "used":2, "cap":2, "deadline":deadline, "open":1}
            call("flow_pass_assert_idle", task=root, error="open_passes")
            invoke(cli, project, "flow","pass","finish","--task",sub,"--key","check","--outcome","Done")
            assert not call("flow_status", task=sub)["open_passes"]
            assert_idle_reply = call("flow_pass_assert_idle", task=root)
            assert assert_idle_reply["idle"]
            call("flow_pass_finish", author={"kind":"owner"}, task=sub, key="check", outcome="Done")
            call("flow_pass_finish", author={"kind":"owner"}, task=root, key="check", outcome="Done", error="conflict")
            assert call("flow_status", task=task)["open_passes"][0]["key"] == "check"
        if case == "rows":
            owner = {"kind":"owner"}
            deadline = "2038-01-01T00:00:00Z"
            call("flow_budget_adopt", author=owner, task=root, used=0, cap=8, deadline=deadline)
            for task in (root, sub):
                call("flow_start", author=owner, task=task)
            call("flow_pass_reserve", author=owner, task=sub, key="review", assignment="Inspect")
            waiting = add("sub_task", "Wait for approval", root)
            call("flow_start", author=owner, task=waiting)
            call("flow_await", author=owner, task=waiting, reason="Need approval", wait_key="approve")
            done = add("task", "Finished work")
            call("flow_start", author=owner, task=done)
            call("flow_close", author=owner, task=done, outcome="Shipped")
            listed = call("flow_list")["items"]
            active = [waiting, *newest_transitions(call, [root, sub])]
            assert [row["task_id"] for row in listed] == [*active, done], listed
            assert [row["task_id"] for row in call("flow_list", state="active")["items"]] == active
            assert not any(row["task_blocked"] for row in listed)
            assert call("flow_list", attention="waiting", state="active")["items"] == [listed[0]]
            assert not call("flow_list", attention="waiting", state="running")["items"]
            call("task_update", author=owner, task=waiting, status="blocked", reason="Approval")
            assert [row["task_id"] for row in call("flow_list")["items"] if row["task_blocked"]] == [waiting]
            empty = call("flow_list", attention="waiting")
            assert not empty["items"]
            assert empty["unavailable"] == []
            rows = {row["task_id"]: row for row in listed}
            assert rows[root]["budget"] == {"used":1, "cap":8, "deadline":deadline, "open":1}
            assert rows[root]["budget_root"] is None and rows[root]["ancestors"] == [] and "root" not in rows[root]
            assert rows[sub]["budget"] is None and rows[sub]["budget_root"] == root
            assert rows[sub]["ancestors"] == [{"id":root, "title":"Check flow history"}]
            assert rows[waiting]["wait"] == {"key":"approve", "reason":"Need approval"}
            assert rows[done]["outcome"] == "Shipped" and rows[done]["budget_root"] is None
            assert all(rows[task]["outcome"] is None for task in (root, sub, waiting))
            for task, row in rows.items():
                last = mcp.call("timeline", project, task=task, event=TRANSITIONS)["items"][0]
                assert row["since"] == last["recorded_at"], (task, row, last)
            status = call("flow_status", task=sub)
            assert status["budget"]["open"] == 1 and status["since"] == rows[sub]["since"]
            expected_passes = {root: 0, sub: 1, waiting: 0}
            for task, count in expected_passes.items():
                assert len(call("flow_status", task=task)["open_passes"]) == count
            terminal = tui.Terminal(stack, temp, binary, cli[2])
            terminal.resize(120, 36)
            terminal.launch(project=project)
            terminal.wait("Check flow history")
            terminal.keys("5")
            terminal.wait("FLOW ·")
            seen = set()
            for _ in range(3):
                screen = terminal.frame(lambda s: any("▌" in row.split("│")[0] and
                    any(task in row.split("│")[0].split() for task in expected_passes if task not in seen)
                    for row in s.splitlines()), "Selected flow unavailable")
                selected = next(row.split("│")[0] for row in screen.splitlines()
                                if "▌" in row.split("│")[0])
                task = next(task for task in expected_passes if task in selected.split())
                count = expected_passes[task]
                terminal.frame(lambda s: f"FLOW · {task}" in s and
                               any(line.split("│")[-2].strip().split() == ["passes", str(count), "open"]
                                   for line in s.splitlines() if line.count("│") >= 3),
                               f"Missing {count} selected open passes for {task}")
                seen.add(task)
                if len(seen) < 3: terminal.keys("Down")
            assert seen == set(expected_passes), seen
            idle = call("flow_pass_assert_idle", task=root, error="open_passes")
            assert idle["detail"] == {"passes":[{"key":"review", "task_id":sub}], "total":1}
        if case == "paging":
            owner = {"kind":"owner"}
            parent = root
            for depth in range(18):
                parent = add("sub_task", f"Level {depth} " + "t" * 200, parent)
            titles = {}
            for index in range(40):
                title = f"Flow {index}"
                task = add("sub_task", title, parent)
                call("flow_start", author=owner, task=task)
                call("flow_pause", author=owner, task=task, checkpoint="c" * 2000)
                titles[task] = title
            mcp_ids, pages = flow_pages(len(titles), lambda c: call("flow_list", **({"cursor": c} if c else {})))
            newest_first = newest_transitions(call, titles)
            assert pages >= 2 and mcp_ids == newest_first, (pages, mcp_ids)
            def cli_page(cursor):
                return json.loads(invoke(cli, project, "flow", "list", "--json", *(["--cursor", cursor] if cursor else [])))
            assert flow_pages(len(newest_first), cli_page) == (newest_first, pages)
            def workspace(cursor):
                reply = mcp.send("tools/call", {"name":"flow_list", "arguments":{"all":True, **({"cursor": cursor} if cursor else {})}})
                assert not reply.get("isError"), reply
                return reply["structuredContent"]
            assert flow_pages(len(newest_first), workspace)[0] == newest_first
            tui_flows(binary, temp, stack, cli[2], project, "Check flow history", newest_first, titles)
        if case == "history":
            big = ("X" + chr(1) * 99) * 100
            call("task_log", task=root, text=big, evidence=big, working_revision=big, author={"kind":"owner"})
            for i in range(17):
                call("task_log", task=root, text=str(i) + "ü" * 2150, author={"kind":"owner"})
            cursor = None
            pages_seen = Pages(19)
            events = {}
            while True:
                page = call("task_history", task=root, limit=20, **({"cursor": cursor} if cursor else {}))
                assert len(json.dumps(page, ensure_ascii=False, separators=(",", ":")).encode()) <= 65536
                pages_seen.accept(page["events"], page["next_cursor"])
                assert page["events"]
                for event in page["events"]:
                    assert event["id"] not in events
                    events[event["id"]] = event
                cursor = page["next_cursor"]
                if cursor is None:
                    break
            assert len(events) == 19, len(events)
            assert list(events) == sorted(events,reverse=True)
            first_log = next(e for e in reversed(events.values()) if e["type"] == "log")
            continuation = first_log["continuations"][0]["cursor"]
            chunks = []
            progress = Chunks(first_log["continuations"][0])
            while continuation:
                part = call("task_read", task=root, cursor=continuation)
                progress.accept(continuation, part)
                chunks.append(part["text"])
                continuation = part["next_cursor"]
            full = json.loads("".join(chunks))
            assert full["text"] == full["evidence"] == full["working_revision"] == big
            assert full["task_id"] == root and full["id"] == first_log["id"]
        if case == "discovery":
            tools = {t["name"]: t for t in mcp.send("tools/list", {})["tools"]}
            schemas = {name: t.get("outputSchema", {}) for name, t in tools.items()}
            checkpoint = "𐄂" * 40960
            call("flow_start", author={"kind":"owner"}, task=root)
            call("flow_pause", author={"kind":"owner"}, task=root, checkpoint=checkpoint)
            status = call("flow_status", task=root)
            inputs = tools["task_read"]["inputSchema"]
            assert inputs["properties"]["cursor"]["type"] == inputs["properties"]["task"]["type"] == "string"
            assert set(inputs["required"]) == {"project", "cursor"}
            call("task_read", cursor=status["continuations"][0]["cursor"], error="invalid_argument")
            call("task_read", task=sub, cursor=status["continuations"][0]["cursor"], error="cursor_stale")
            recovered = status["checkpoint"]
            continuation = status["continuations"][0]["cursor"]
            assert isinstance(continuation,str)
            progress = Chunks(status["continuations"][0])
            while continuation:
                part = call("task_read", task=root, cursor=continuation)
                progress.accept(continuation, part)
                recovered += part["text"]
                continuation = part["next_cursor"]
            assert recovered == checkpoint
            log = call("task_log", task=root, text="match probe", author={"kind":"owner"})
            page = call("task_history", task=root)
            for tool, answer in [("task_log", log), ("task_history", page)]:
                assert set(schemas[tool]["required"]) <= set(answer)
                assert {"task_id", "project"} <= set(answer)
            invoke(cli, project, "task", "log", root, "match probe again")
            logs = mcp.call("timeline", project, task=root, event=["log"])["items"]
            assert {r["text"] for r in logs} >= {"match probe", "match probe again"}
            terminal_page = json.loads(invoke(cli, project, "task", "history", root, "--limit", "1","--json"))
            assert isinstance(terminal_page["next_cursor"],str)
            assert "continuations" in schemas["flow_status"]["properties"]


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    cases = ["history", "identity", "conflict", "passes", "discovery", "scope", "rows", "paging"]
    parser.add_argument("--case", choices=cases)
    args = parser.parse_args()
    for name in [args.case] if args.case else cases:
        with tempfile.TemporaryDirectory(prefix="ori-flow-") as tmp:
            verify(str(Path(args.binary).resolve()), Path(tmp).resolve(), name)
            print(f"{name} passed")
