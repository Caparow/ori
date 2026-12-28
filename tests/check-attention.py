"""Check attention and decision ownership through project and workspace requests."""
from contextlib import ExitStack
from json import dumps, loads
import os
from pathlib import Path
import sys
import subprocess
from urllib.request import urlopen
import tempfile

from support.paging import Pages
from support.daemon import start_daemon as start
from support.harness import Mcp, invoke


def verify(binary, directory):
    with ExitStack() as stack:
        cli = start(stack, str(binary), directory / "registry", os.environ)
        mcp = Mcp(cli)
        with urlopen("http://127.0.0.1:" + cli[2] + "/admin/vocabulary.js", timeout=5) as response:
            module = response.read()
        subprocess.run(["node","--check","--input-type=module"],input=module,check=True, timeout=15)
        subprocess.run(["node", "--input-type=module", "-e", """
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const vocabulary = await import("data:text/javascript;base64," + readFileSync(0).toString("base64"));
assert.deepEqual({
  counts: "counts" in vocabulary,
  attentionSections: "attentionSections" in vocabulary,
  findingSeverities: vocabulary.findingSeverities,
}, { counts: false, attentionSections: false, findingSeverities: ["low", "medium", "high", "critical"] });
"""], input=module, check=True, timeout=15)
        subprocess.run(["node","--input-type=module"],input=module + b"""
if (events.note !== "Note added" || events.log !== "Log entry" || actions.task_reopen !== "Reopen"
    || authorLabel(null) !== "Unknown" || authorLabel({kind:"owner"}) !== "Owner"
    || authorLabel({kind:"agent"}) !== "Unknown"
    || timestamp("2026-09-01T10:00:00Z", Date.UTC(2026,8,1,10)) !== "1 Sep 2026 10:00 (just now)"
    || !taskView.tabs.includes("Timeline") || !timelineTypes.includes("status") || timelineTypes.includes("paused")) process.exit(1);
const rows = [
  [{type:"task",status:"closed",disposition:"rejected"}, "rejected"],
  [{type:"task",status:"closed",disposition:"completed"}, "closed"],
  [{type:"task",status:"planned",disposition:"rejected"}, "planned"],
  [{type:"decision",status:"closed",disposition:"rejected"}, "answered"],
  [{type:"decision",status:"open"}, "open"],
  [{type:"decision",status:"closed",resolution:"dropped"}, "dropped"],
];
for (const [row, expected] of rows) {
  if (displayStatus(row) !== expected) { console.error(JSON.stringify(row), displayStatus(row)); process.exit(1); }
}
if (displayStatus({type:"task"}) !== undefined || flows.waiting !== "Waiting"
    || eventVerbs.status !== "changed status of" || decisionEventVerbs.created !== "asked"
    || ownerEventVerbs.flow_await !== "are waiting for a reply on"
    || timelineGroups.map(group => group.key).join() !== "status,notes,logs,decisions,files,flows,lifecycle"
    || createdGroups.decision !== "decisions") process.exit(1);
""",check=True, timeout=15)
        fixture = loads((Path(__file__).with_name("fixtures") / "rejected-task.json").read_text())
        subprocess.run(["node","--input-type=module"],input=module + ("""
const fixture = %s;
const label = row => { const key = displayStatus(row); return status[key] ?? decisions[key] ?? closures[key] ?? key; };
const failures = [];
const check = (name, actual, expected) => { if (actual !== expected) failures.push([name, actual, expected]); };
check("task", label(fixture.task), fixture.expected.task);
for (const name of ["status_event", "reopen_event"]) {
  const event = fixture[name];
  const from = label({type: event.task_type, status: event.previous_status, disposition: event.previous_disposition});
  const to = label({type: event.task_type, status: event.new_status, disposition: event.patch.disposition});
  check(name, "changed status from " + from + " to " + to + " on", fixture.expected[name]);
}
if (failures.length) { console.error(JSON.stringify(failures)); process.exit(1); }
""" % dumps(fixture)).encode(),check=True, timeout=15)
        owner = {"kind": "owner"}
        agent = {"kind": "agent", "agent": "fixture", "session": "setup"}

        def add(project, title, desc=None, *, kind="task", **attrs):
            if desc is not None:
                attrs["desc"] = desc
            return mcp.call("task_add", project, type=kind, title=title, author=agent, **attrs)["id"]

        projects = [directory / name for name in ("alpha", "beta")]
        expected = []
        for project in projects:
            project.mkdir()
            invoke(cli, project, "project", "add", "--key", "REL")
            root = add(project, "Release", "Coordinate work", lens="tests")
            child = add(project, "Check build", "Await user", parent=root, status="blocked")
            active = add(project, "Check build", "Compare versions", parent=child, status="in-progress")
            decision = add(project, "Which build?", parent=active, kind="decision", options=["same", "same"])
            expected.append((project, root, child, active, decision))

        def require(page, selected):
            n = len(selected)
            assert page["counts"]["blocked"] == n, page["counts"]
            assert page["counts"]["in_progress"] == n, page["counts"]
            assert page["counts"]["open_tasks"] == n
            assert page["counts"]["needs_input"] == 3*n
            for key, index in (("blocked", 2), ("in_progress", 3)):
                pairs = {(row["project"], row["id"], row["root"]["id"]) for row in page[key]}
                assert len(page[key]) == len(pairs)
                assert pairs == {(str(row[0]), row[index], row[1]) for row in selected}, pairs
            for row in page["blocked"]:
                root = next(r[1] for r in selected if str(r[0]) == row["project"])
                assert row["reason"] is None and row["recorded_at"], row
                assert row["ancestors"] == [{"id": root, "title": "Release"}] and row["ancestors_omitted"] == 0, row
            questions = {(q["project"], q["id"], q["parent"], q["root"]["id"]) for q in page["decisions_open"]}
            assert len(page["decisions_open"]) == len(questions)
            assert questions == {(str(p), d, active, root) for p, root, _, active, d in selected}
            assert all(q["parent_title"] == "Check build" and q["created_at"] and
                       q["asker"] == {"kind":"agent", "agent":"fixture", "session":"setup"}
                       for q in page["decisions_open"])

        project, root, child, active, decision = expected[0]
        detail = mcp.call("task_show",project,task=active)
        ancestor = mcp.call("task_show",project,task=root)
        question = mcp.call("task_show",project,task=decision)
        tree = mcp.call("task_list", project, parent=active)["items"]
        assert detail["parent_title"] == "Check build" and detail["root"] == {"id":root,"title":"Release"}, detail
        assert detail["counts"] == {"children":1,"child_done":0,"child_total":0,"decisions":1,"notes":0,"logs":0,"artifacts":0,"links":0}, detail
        assert detail["branch_counts"]["tasks"] == 2
        assert question["author"] == agent and "asker" not in question
        assert detail["pending_decision"]["id"] == decision and detail["pending_decision"]["asker"] == agent
        assert detail["updated_at"] and ancestor["pending_decision"] is None
        mcp.call("task_note",project,task=root,author=owner,text="Count my note")
        mcp.call("task_log",project,task=root,author=agent,text="Count my log")
        mcp.call("artifact_link",project,author={"kind":"owner"}, task=root,name="report",location="https://example.org/report")
        mcp.call("task_link",project,author={"kind":"owner"}, task=root,targets=[active],relation="relate")
        counts=mcp.call("task_show",project,task=root)["counts"]
        assert counts == {"children":1,"child_done":0,"child_total":1,"decisions":0,"notes":1,"logs":1,"artifacts":1,"links":1},counts
        assert mcp.call("task_show",project,task=active)["counts"]["links"]==1
        assert detail["needs_input"] and ancestor["needs_input"] and not question["needs_input"]
        assert not next(r for r in tree if r["id"]==decision)["needs_input"]
        for row in expected:
            require(mcp.call("project_status", row[0]), [row])
        workspace = mcp.send("tools/call", {"name":"project_status", "arguments":{"all":True}})["structuredContent"]
        require(workspace, expected)
        assert {(row["project"], row["key"]) for row in workspace["projects"]} == {(str(p), "REL") for p in projects}
        assert mcp.call("project_status", projects[1])["key"] == "REL"
        def expanded(scope, attention):
            pages_seen = Pages(len(wanted))
            fields = dict(scope, attention=attention, limit=1)
            found = []
            while True:
                reply = mcp.send("tools/call", {"name":"task_list","arguments":fields})
                assert not reply.get("isError"), reply
                page = reply["structuredContent"]
                pages_seen.accept(page["items"], page["next_cursor"])
                found.extend((row.get("project",scope.get("project")), row["id"]) for row in page["items"])
                if not page["next_cursor"]: return found
                assert fields.get("cursor") != page["next_cursor"]
                fields["cursor"] = page["next_cursor"]

        for queue, indices in (("blocked",[2]),("in_progress",[3]),("needs_input",[1,2,3])):
            wanted = {(str(row[0]), row[i]) for row in expected for i in indices}
            result = expanded({"all":True},queue)
            assert len(result) == len(wanted) and set(result)==wanted,(queue,result,wanted)
            result = expanded({"project":str(expected[0][0])},queue)
            assert len(result) == len(set(result))
            assert set(result) == {v for v in wanted if v[0]==str(expected[0][0])}
        context = ("reason", "recorded_at", "root", "ancestors", "ancestors_omitted")
        def contexts(rows):
            return {(row["project"], row["id"]): [row[field] for field in context] for row in rows}
        for scope in ({"all": True}, {"project": str(expected[0][0])}):
            status = mcp.send("tools/call", {"name":"project_status","arguments":scope})["structuredContent"]
            listed = mcp.send("tools/call", {"name":"task_list","arguments":{**scope, "attention":"blocked"}})["structuredContent"]
            assert contexts(listed["items"]) == contexts(status["blocked"]) and listed["items"], (listed, status["blocked"])
            assert all(row["all_decisions"] == 1 and row["answered_decisions"] == 0
                       and row["flow_states"] == {} for row in status["projects"]), status["projects"]
        current = mcp.send("tools/call",{"name":"project_status","arguments":{"all":True,"limit":1}})["structuredContent"]
        assert current["more"]["needs_input"] and current["more"]["blocked"] and current["more"]["in_progress"]
        assert current["more"]["reviews"] and len(current["reviews"]) == 1
        assert current["counts"]["active_projects"]==2
        scoped = mcp.call("project_status", expected[0][0])["counts"]
        assert (scoped["all_tasks"],scoped["archived_tasks"]) == (1,0),scoped
        project, root, _, active, decision = expected[0]
        mcp.call("task_answer", project, task=decision, answer=3, author=owner, error="invalid_argument")
        chosen = mcp.call("task_answer", project, task=decision, answer=2, author=owner)
        assert mcp.call("task_show",project,task=active)["pending_decision"] is None
        assert (chosen["answer"], chosen["chosen_option"], chosen["answerer"]) == ("same", 2, owner)
        opened = mcp.call("task_reopen", project, task=decision, reason="Changed priorities", author=agent)
        assert opened["status"] == "in-progress" and opened["chosen_option"] is None
        free = mcp.call("task_answer", project, task=decision, answer="2", author=agent)
        assert free["answer"] == "2" and free["chosen_option"] is None and free["answerer"] == agent
        mcp.call("task_update", project, author={"kind":"owner"}, task=root, status="closed")
        require(mcp.call("project_status", project), [])
        assert mcp.call("task_decisions", project, state="open")["items"] == []
        for resolution in ("answered", "any"):
            history = mcp.call("task_decisions", project, state=resolution)["items"]
            assert [q["id"] for q in history] == [decision] and history[0]["ancestor_historical"]
        closed_counts = mcp.call("project_status", project)["counts"]
        assert [closed_counts[key] for key in ("open_decisions", "answered_decisions", "all_decisions")] == [0, 1, 1]

        branch = add(project, "Review archive")
        questions = [add(project, "Archive question", kind="decision", parent=branch) for _ in range(5)]
        for question in questions[:4]:
            mcp.call("task_answer", project, task=question, answer="Accepted", author=owner)
        mcp.call("task_archive", project, task=branch, archive_disposition="cancelled", author=owner)
        for mode, wanted in [("open",set()),("answered",set(questions[:4])),("any",set(questions))]:
            historical = mcp.call("task_decisions", project, task=branch, state=mode)["items"]
            assert len(historical) == len(wanted)
            assert {q["id"] for q in historical} == wanted
            assert all(q["ancestor_historical"] and q["root"]["id"] == branch for q in historical)
        mcp.call("task_answer", project, task=questions[-1], answer="Too late", author=owner,error="conflict")
        for mode, wanted in [("open",set()),("answered",set(questions[:4])),(None,set(questions))]:
            args = {"all":True, "text":"Archive question"}
            if mode:
                args["state"] = mode
            result = mcp.send("tools/call", {"name":"task_decisions","arguments":args})["structuredContent"]
            assert len(result["items"]) == len(wanted)
            assert {q["id"] for q in result["items"]} == wanted, result

        leaf = add(project, "Wait for review", status="blocked")
        child = add(project, "A child", parent=leaf)
        bad_log = mcp.call("task_log", project, task=child, text="Attempt", author=owner, error="invalid_argument")
        assert leaf in bad_log["message"]
        mcp.call("task_archive", project, task=leaf, archive_disposition="finished", author=owner, error="invalid_argument")
        archived = mcp.call("task_archive", project, task=leaf, archive_disposition="cancelled", author=owner)
        assert archived["archived"]
        restored = mcp.call("task_reopen", project, task=leaf, author=owner, reason="Review resumed")
        assert not restored["archived"] and restored["status"] == "blocked"
        closed = add(project, "Finished", status="closed")
        archive_reply = mcp.call("task_archive", project, task=closed, author=agent)
        assert archive_reply["disposition"] == "completed"
        reopen_reply = mcp.call("task_reopen", project, task=closed, author=agent)
        assert reopen_reply["status"] == "closed"

        notes = ["Note %d" % n for n in range(10)]
        for note in notes:
            mcp.call("task_note", project, task=leaf, text=note, author=agent)
        recent = mcp.call("timeline", project, task=leaf, limit=10)
        assert [event["text"] for event in recent["items"]] == notes[::-1]
        assert all(event["author"] == agent for event in recent["items"])
        import json
        task_title_term = len(recent["items"]) * len(',"task_title":'.encode() + json.dumps("Wait for review").encode())
        assert len(json.dumps(recent, separators=(",", ":")).encode()) < 4096 + task_title_term
        first = mcp.call("task_history", project, task=leaf, limit=3)
        second = mcp.call("task_history", project, task=leaf, limit=3, cursor=first["next_cursor"])
        assert [e["note"]["text"] for e in first["events"] + second["events"]] == notes[::-1][:6]
        assert all(None not in e.values() for e in first["events"])

        for p in projects:
            p.rename(p.with_name(p.name + "-offline"))
        for op in ("project_status", "task_list", "timeline", "task_decisions"):
            reply = mcp.send("tools/call", {"name": op, "arguments": {"all": True}})
            assert not reply.get("isError"), reply
            page = reply["structuredContent"]
            affected = page["projects"] if op == "project_status" else page["unavailable"]
            assert len(affected) == len(projects), (op, affected)
            assert all(isinstance(row["error"], dict) and row["error"]["code"] and row["error"]["fix"]
                       for row in affected), (op, affected)
            if op == "project_status":
                assert page["counts_complete"] is False
                assert all(row["key"] is None and row["default_key"] == Path(row["project"]).name.upper()
                           for row in affected), affected
                assert "No tasks currently need attention" not in reply["content"][0]["text"]
                assert "Check" in reply["content"][0]["text"]
        for verbose in (True, False):
            search = mcp.send("tools/call", {"name":"search_query","arguments":{"all":True,"text":"review","mode":"exact","verbose":verbose}})
            result = search["structuredContent"]
            assert result["partial"] and not result["items"]
            assert sorted(row["project"] for row in result["coverage"]) == sorted(map(str, projects)), result
            assert all(row["state"] == "unavailable" and isinstance(row.get("error"),dict) and row["error"].get("fix") for row in result["coverage"]), result
            assert "No matches." not in search["content"][0]["text"] and "Check" in search["content"][0]["text"]
        for p in projects:
            p.with_name(p.name + "-offline").rename(p)
        assert mcp.send("tools/call", {"name":"project_status", "arguments":{"all":True}})["structuredContent"]["counts_complete"]


def verify_decision_order(binary, directory):
    with ExitStack() as stack:
        cli = start(stack, str(binary), directory / "registry", os.environ)
        mcp = Mcp(cli)
        agent = {"kind": "agent", "agent": "fixture", "session": "order"}
        first, second = (directory / name for name in ("first", "second"))
        for project in (first, second):
            project.mkdir()
            invoke(cli, project, "project", "add")
        created = []
        for project in (second, first):
            parent = mcp.add_task(project, "Collect answers", "Hold questions")
            for n in range(10):
                question = mcp.call("task_add", project, type="decision", parent=parent, author=agent,
                                    title=f"Question {n}")
                created.append((str(project), question["id"]))
        page = mcp.send("tools/call", {"name":"project_status", "arguments":{"all":True}})["structuredContent"]
        listed = [(row["project"], row["id"]) for row in page["decisions_open"]]
        assert set(listed) == set(created[:12]) and len(listed) == 12, listed
        times = [row["created_at"] for row in page["decisions_open"]]
        assert times == sorted(times), times
        assert page["more"]["decisions_open"] and page["counts"]["open_decisions"] == 20, page["counts"]


def dashboard(cli, mcp, cwd, scope):
    args = ["project", "status"]
    if scope.get("all"):
        args.append("--all")
    if "limit" in scope:
        args.extend(["--limit", str(scope["limit"])])
    reply = mcp.send("tools/call", {"name": "project_status", "arguments": scope})
    assert not reply.get("isError"), reply
    page = reply["structuredContent"]
    data = loads(invoke(cli, cwd, *args, "--json"))
    queues = {"decisions_open": "Decisions waiting", "needs_input": "Needs input",
              "blocked": "Blocked", "in_progress": "In progress"}
    for key in ("counts", "counts_complete", "flow_states", "more", *queues):
        assert data[key] == page[key], (key, data[key], page[key])
    text = reply["content"][0]["text"].partition("\nRecent changes")[0].rstrip()
    commands = [args, []] if scope == {"all": True} else [args]
    for command in commands:
        output = invoke(cli, cwd, *command).partition("\nRecent changes")[0].rstrip()
        assert output == text, (command, output, text)
    summary, *sections = text.split("\n\n")
    populated = [(key, label) for key, label in queues.items() if page[key]]
    for (key, label), section in zip(populated, sections, strict=True):
        heading, *lines = section.splitlines()
        assert heading == label, section
        if page["more"][key]:
            assert lines.pop() == "More available", section
        for row, line in zip(page[key], lines, strict=True):
            assert line.startswith(f"{row['id']}  {row['title']}  "), section
    return page, summary.splitlines()


def verify_closed_waiting(binary, directory):
    with ExitStack() as stack:
        cli = start(stack, str(binary), directory / "registry", os.environ)
        mcp = Mcp(cli)
        owner = {"kind": "owner"}
        workspace = {"all": True}
        _, lines = dashboard(cli, mcp, directory, workspace)
        assert lines == ["Needs you", "0 projects, 0 open tasks, 0 open decisions",
                         "Register a project with ori project add PATH."], lines
        project = directory / "lamp"
        project.mkdir()
        invoke(cli, project, "project", "add")
        root = mcp.add_task(project, "Signal", "Cargo", status="in-progress")
        mcp.call("flow_start", project, task=root, author=owner)
        mcp.call("task_update", project, task=root, status="closed", author=owner)
        summary = ["Needs you", "1 project, 0 open tasks, 0 open decisions"]
        page, lines = dashboard(cli, mcp, project, workspace)
        assert page["counts"]["waiting_flows"] == 0 and lines == [*summary, "No tasks currently need attention."], lines
        mcp.call("flow_await", project, task=root, author=owner, wait_key="cargo", reason="Repair")
        for scope in ({"project": str(project)}, workspace):
            page, lines = dashboard(cli, mcp, project, scope)
            assert page["counts_complete"] and page["counts"]["waiting_flows"] == page["counts"]["attention"] == 1
            assert not any(page[key] for key in ("decisions_open", "needs_input", "blocked", "in_progress"))
            assert lines == [*summary, "1 waiting flow"], lines
        missing = directory / "missing"
        missing.mkdir()
        invoke(cli, missing, "project", "add")
        missing.rename(directory / "offline")
        page, lines = dashboard(cli, mcp, project, workspace)
        assert not page["counts_complete"] and page["counts"]["waiting_flows"] == 1
        error, = [row["error"] for row in page["projects"] if row["project"] == str(missing)]
        partial = ["Needs you", "1 of 2 projects unavailable.",
                   f"Unavailable  {missing}  {error['message']}  {error['fix']}",
                   "Attention in readable projects", "2 projects, 0 open tasks, 0 open decisions"]
        assert lines == [*partial, "1 waiting flow"], lines
        mcp.call("flow_close", project, task=root, author=owner, outcome="Repaired")
        _, lines = dashboard(cli, mcp, project, workspace)
        assert lines == [*partial, "No tasks need attention in the readable projects."], lines
        project.rename(directory / "moved")
        page, lines = dashboard(cli, mcp, directory, workspace)
        assert not page["counts_complete"]
        diagnostics = [f"Unavailable  {row['project']}  {row['error']['message']}  {row['error']['fix']}"
                       for row in page["projects"]]
        assert lines == ["Needs you", "2 of 2 projects unavailable.", *diagnostics], lines


def verify_single_count(binary, directory):
    """A task counts once in attention: in the first of Decisions, Blocked, Waiting on a reply that applies."""
    with ExitStack() as stack:
        cli = start(stack, str(binary), directory / "registry", os.environ)
        mcp = Mcp(cli)
        owner = {"kind": "owner"}
        project = directory / "single"
        project.mkdir()
        invoke(cli, project, "project", "add")
        blocked = mcp.call("task_add", project, type="task", title="Blocked and waiting", status="blocked", author=owner)["id"]
        waiting = mcp.call("task_add", project, type="task", title="Only waiting", status="in-progress", author=owner)["id"]
        decision = mcp.call("task_add", project, type="decision", parent=waiting, title="Which?", author=owner)["id"]
        for task in (blocked, waiting, decision):
            mcp.call("flow_start", project, task=task, author=owner)
            mcp.call("flow_await", project, task=task, author=owner, reason="Need a reply", wait_key=task)
            if task == blocked:
                page, lines = dashboard(cli, mcp, project, {"all": True})
                assert page["flow_states"]["waiting"] == 1 and page["counts"]["waiting_flows"] == 0
                assert lines == ["Needs you", "1 project, 2 open tasks, 1 open decision"], lines
        for scope in ({"project": str(project)}, {"all": True}):
            page, lines = dashboard(cli, mcp, project, scope)
            assert page["counts"]["waiting_flows"] == 1 and page["counts_complete"]
            assert lines == ["Needs you", "1 project, 2 open tasks, 1 open decision", "1 waiting flow"], lines
            counts = page["counts"]
            assert (counts["open_decisions"], counts["blocked"], counts["attention"]) == (1, 1, 3), counts
            for section, task in (("blocked", blocked), ("needs_input", waiting), ("in_progress", waiting)):
                row, = page[section]
                assert (row["id"], row["flow_state"], row["wait_key"]) == (task, "waiting", task), row
            assert page["flow_states"] == page["projects"][0]["flow_states"] == {"waiting": 3}, page["flow_states"]
        row = mcp.send("tools/call", {"name": "project_status", "arguments": {"all": True}})["structuredContent"]["projects"][0]
        assert row["attention"] == 3 and row["waiting_flows"] == 1, row
        roots = [mcp.call("task_add", project, type="task", title=f"Work {n}",
                          status="in-progress", author=owner)["id"] for n in range(2)]
        reply = mcp.add_task(project, "Another reply", "Waiting")
        mcp.call("flow_start", project, task=reply, author=owner)
        mcp.call("flow_await", project, task=reply, author=owner, reason="Reply", wait_key=reply)
        for scope in ({"project": str(project)}, {"all": True}):
            page, lines = dashboard(cli, mcp, project, dict(scope, limit=1))
            assert page["flow_states"]["waiting"] == 4 and page["counts"]["waiting_flows"] == 2
            assert page["more"]["in_progress"] and len(page["in_progress"]) == 1
            assert lines == ["Needs you", "1 project, 5 open tasks, 1 open decision", "2 waiting flows"], lines
            for tool, filters, field, wanted in (
                ("task_list", dict(root=True, attention="in_progress_roots", exclude_decisions=True), "id", roots),
                ("flow_list", dict(attention="waiting"), "task_id", [waiting, reply]),
            ):
                args = dict(scope, **filters, limit=1)
                found = []
                for _ in wanted:
                    result = mcp.send("tools/call", {"name": tool, "arguments": args})
                    assert not result.get("isError"), result
                    page = result["structuredContent"]
                    item, = page["items"]
                    found.append(item[field])
                    args["cursor"] = page["next_cursor"]
                assert args["cursor"] is None and sorted(found) == sorted(wanted), found


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        verify_closed_waiting(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
    with tempfile.TemporaryDirectory() as tmp:
        verify_single_count(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
    with tempfile.TemporaryDirectory() as tmp:
        verify_decision_order(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
