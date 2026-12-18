"""Golden output through the CLI and its private daemon."""
from contextlib import ExitStack
from datetime import datetime
import json
import os
from pathlib import Path
import runpy
import shlex
import subprocess
import sys
import tempfile
import time

start = runpy.run_path(str(Path(__file__).parent / "support/daemon.py"))["start_daemon"]


def check(binary, root):
    with ExitStack() as stack:
        project = root / "work"
        project.mkdir()
        cli = start(stack, binary, root / "registry", os.environ)

        def run(*args, **opts):
            return subprocess.run([*cli, *args], cwd=project, text=True, capture_output=True, timeout=15, **opts)

        def output(*args, **opts):
            result = run(*args, **opts)
            assert result.returncode == 0, (args, result.stderr)
            assert result.stderr == "", result.stderr
            return result.stdout

        assert output() == ("Needs you\n0 projects, 0 open tasks, 0 open decisions\n"
                            "Register a project with ori project add PATH.\n")
        added = output("project", "add", "--key", "UX")
        assert added == (f"Registered {project} (UX)\nView work with ori project status. "
                         "Create a task with ori task add --type task --title TITLE.\n")
        assert output("project", "list") == f"{project}\n"
        query = "--owner's task"
        empty = output("search", "query", "--mode", "exact", "--", query)
        assert "No matches in work." in empty.splitlines(), empty
        prefix = "Search all projects with "
        hint, = (line for line in empty.splitlines() if line.startswith(prefix))
        command = shlex.split(hint.removeprefix(prefix))
        assert command == ["ori", *cli[1:], "search", "query", "--all", "--mode", "exact", "--", query], command
        wide = subprocess.check_output([binary, *command[1:]], cwd=project, text=True)
        assert "No matches in registered projects." in wide and prefix not in wide, wide
        for command in (("project", "status"), ("mcp", "call", "project_status", "{}")):
            missing = run("--project", str(root / "missing"), *command)
            assert missing.returncode == 2 and not missing.stdout, missing
            assert missing.stderr.startswith("unregistered_project:") and "ori project add PATH" in missing.stderr, missing
        raw = json.loads(output("task", "add", "--type", "task", "--title", "Publish checks", "--json"))
        task = raw["id"]
        other = json.loads(output("task", "add", "--type", "task", "--title", "Subtree witness", "--json"))["id"]
        deadline = time.monotonic() + 10
        while other not in output("search", "query", "--mode", "exact", "Subtree witness"):
            assert time.monotonic() < deadline, "The sibling task was not indexed"
            time.sleep(.05)
        scoped = output("search", "query", "--mode", "exact", "--task", task, "--active-only",
                        "--limit", "3", "--verbose", "Subtree witness")
        assert f"No matches in {task} and its descendants in work." in scoped.splitlines(), scoped
        widened = shlex.split(next(line.removeprefix(prefix) for line in scoped.splitlines() if line.startswith(prefix)))
        assert "--active-only" in widened and "--verbose" in widened and widened[widened.index("--limit") + 1] == "3"
        assert other in subprocess.check_output([binary, *widened[1:]], cwd=project, text=True)
        filters = ("--field", "description", "--field", "title", "--type", "task",
                   "--status", "planned", "--status", "blocked", "--archived=false")
        compact = json.loads(output("search", "query", "Subtree witness", "--json", *filters))
        match, = compact["items"]
        assert match["task"] == other and match["field"] == "title" and match["text"] == "Subtree witness"
        assert "snippet" not in match and "project" not in match and "coverage" not in compact
        verbose = json.loads(output("search", "query", "Subtree witness", "--json", "--verbose", *filters))
        assert verbose["items"][0]["snippet"] == match["text"] and verbose["coverage"]
        assert prefix not in output("search", "query", "missing", *filters)
        output("task", "archive", other, "--archive-disposition", "completed")
        shown = output("task", "show", task)
        assert shown == f"{task}  Publish checks  [Planned]  {project}\n", repr(shown)
        question = output("task", "add", "--type", "decision", "--parent", task, "--title", "Proceed?",
                          "--option", "Publish", "--option", "Wait")
        assert question.count("(recommended)") == 1 and "  1. Publish (recommended)\n  2. Wait\n" in question
        decision = question.split()[0]
        decisions = output("task", "decisions", task, "--open")
        assert "[Open]" in decisions and "Asked by Owner on " in decisions, decisions
        dashboard = output()
        assert "1 project, 1 open task, 1 open decision\n" in dashboard, dashboard
        sections = [dashboard.index(label) for label in ("Decisions waiting", "Needs input", "Recent changes")]
        assert sections == sorted(sections) and task in dashboard and decision in dashboard, dashboard
        output("task", "answer", decision, "2", "--reason", "Wait for review")
        shown = output("task", "show", decision)
        assert "[Answered]" in shown, shown
        assert "Answer: Wait\nAnswered by: Owner\nReason: Wait for review\n" in shown, shown
        output("task", "note", task, "-", input="Unicode 界")
        assert "Note from Owner: Unicode 界\n" in output("task", "show", task)
        output("task", "log", task, "Time witness")
        log = json.loads(output("timeline", "--task", task, "--event", "log", "--json"))["items"][0]
        instant = datetime.fromisoformat(log["recorded_at"].replace("Z", "+00:00"))
        display_time = instant.strftime("%-d %b %Y %H:%M (just now)")
        history = output("task", "history", task)
        assert display_time in next(line for line in history.splitlines() if "Time witness" in line)
        timeline = output("timeline", "--event", "log")
        assert log["recorded_at"] in timeline and "Time witness" in timeline
        assert "Time witness" not in output()
        assert run("project", "activity").returncode != 0
        assert run("timeline", "--kind", "log").returncode != 0
        assert "recap" in output("--help")
        help_text = output("recap", "--help")
        assert "Owner events except imports" in help_text
        assert any("--event" in line and "created, updated" in line and "Repeatable." in line
                   for line in help_text.splitlines())
        assert any("--limit" in line and "[1–100]" in line for line in help_text.splitlines())
        invalid = run("recap", "--event", "bogus")
        assert invalid.returncode and "invalid event: expected created, updated," in invalid.stderr, invalid
        invalid = run("task", "show", "UX-T-999")
        assert invalid.returncode == 2 and not invalid.stdout and "not_found:" in invalid.stderr and "Check the identifier" in invalid.stderr, invalid
        rows = json.loads(output("task", "list", "--json"))
        wrapped = json.loads(output("mcp", "call", "task_list", "{}"))
        assert wrapped == rows
        assert {"severity", "assignee", "blocks", "blocks_count"} <= rows["items"][0].keys()
        output("task", "update", task, "--next", "Review the report")
        root, = (r for r in json.loads(output("project", "status", "--json"))["items"] if r["id"] == task)
        assert root["next"] == "Review the report", root
        nested = json.loads(output("timeline", "--task", task, "--descendants", "--json"))
        assert {r["task_id"] for r in nested["items"]} == {task, decision}
        assert {r["task_title"] for r in nested["items"]} == {"Publish checks", "Proceed?"}
        context = json.loads(output("task", "list", "--type", "decision", "--view", "all", "--tree-context", "--json"))
        assert [(r["id"], r.get("context")) for r in context["items"]] == [(task, True), (decision, None)], context
        origin = output("task", "show", task, "--json")
        assert json.loads(origin)["id"] == task and "Note from" not in origin
        read_end, write_end = os.pipe()
        os.close(read_end)
        try:
            result = subprocess.run([*cli, "mcp", "tools"], stdout=write_end, stderr=subprocess.PIPE, timeout=15)
        finally:
            os.close(write_end)
        assert result.returncode == 0 and not result.stderr, result
        mcp = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))["Mcp"](cli)
        author = {"kind":"owner"}
        assert "More available" not in output("project","status","--limit","1")
        for index in range(51):
            created = mcp.call("task_add",project,type="task",title=f"PageWitness {index}",
                               status="blocked",author=author)
            mcp.call("flow_start",project,task=created["id"],author=author)
        for limit, more in [(50, True), (51, False)]:
            args = ("project", "status", "--limit", str(limit))
            summary = json.loads(output(*args, "--json"))
            assert summary["more"]["blocked"] == more
            assert ("More available" in output(*args).splitlines()) == more
            reply = mcp.send("tools/call", {"name":"project_status",
                             "arguments":{"project":str(project), "limit":limit}})
            assert reply["structuredContent"]["more"]["blocked"] == more
            assert ("More available" in reply["content"][0]["text"].splitlines()) == more
        for flag, arg in (("--limit","1"), ("--cursor","opaque")):
            failure = run("flow", "status", task, flag, arg)
            assert failure.returncode and "unknown option" in failure.stderr
        assert "YYYY-MM-DDTHH:MM:SSZ" in output("flow","budget","adopt","--help")
        deadline = time.monotonic() + 15
        query = ("search","query","PageWitness","--mode","exact")
        while len(json.loads(output(*query, "--json", "--limit","100"))["items"]) != 51:
            assert time.monotonic() < deadline
            time.sleep(.05)
        for args in (("flow","list"), query):
            first = output(*args)
            cursor = first.split("Next cursor: ")[1].strip()
            assert cursor
            remaining = output(*args, "--cursor", cursor, "--limit", "100")
            assert "PageWitness" in remaining and "Next cursor:" not in remaining
            assert "Next cursor:" in output(*args, "--limit", "1")
        payload = "ByteWitness " + "界" * 4000
        output("task","update",task,"--desc",payload)
        deadline = time.monotonic()+15
        while not (hits := json.loads(output("search","query","ByteWitness","--mode","exact","--json"))["items"]):
            assert time.monotonic() < deadline
            time.sleep(.05)
        read = ("search","read",hits[0]["hit"],"--offset","0")
        first = json.loads(output(*read,"--json"))
        chunk = run(*read)
        assert chunk.returncode == 0 and chunk.stdout == first["text"]
        offset = first["next_offset"]
        assert len(chunk.stdout.encode()) == offset and chunk.stderr == f"Next offset: {offset}\n"
        assert chunk.stdout + output("search","read",hits[0]["hit"],"--offset",str(offset)) == payload
    for command in (("project","list"), ("mcp","tools")):
        result = run(*command)
        assert result.returncode == 2 and not result.stdout, result
        assert result.stderr.splitlines() == [
            f"daemon_unreachable: Cannot connect to Ori at 127.0.0.1:{cli[2]}.",
            "Start the daemon with `ori serve` and check the selected port.",
        ], result.stderr
    print("CLI workspace, registration, decision, attribution, raw JSON, errors and closed pipes verified.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-cli-output-") as directory:
        check(str(Path(sys.argv[1]).resolve(strict=True)), Path(directory).resolve())
