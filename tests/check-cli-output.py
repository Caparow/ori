"""Golden output through the CLI and its private daemon."""
from contextlib import ExitStack
from datetime import datetime
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys
import time
import tempfile
from threading import Thread
from urllib.request import Request, urlopen
from support.search import until
from support.daemon import start_daemon as start
from support.harness import Mcp


def check_status(binary, root):
    work = root / "status"
    work.mkdir()
    with ExitStack() as stack:
        cli = start(stack, binary, root / "status-registry", os.environ)
        origin = f"http://127.0.0.1:{cli[2]}"

        def output(*args):
            return subprocess.check_output([*cli, *args], cwd=work, text=True, timeout=15)

        assert "init [PATH]" in output("--help") and "status " in output("--help")
        assert "--json" in output("--help") and "--project" in output("--help")
        for args in [("serve",), ("mcp", "tools")]:
            assert "--project" not in output(*args, "--help")
        for args in [("tui",), ("mcp", "call")]:
            assert "--project" in output(*args, "--help")
        assert "ori project add" in output("init", "--help")
        assert "--json" in output("status", "-h")
        for args in [("status", "--project", "."), ("status", "--all"), ("status", "init"),
                     ("init", ".", "--project", "."), ("init", "--key")]:
            bad = subprocess.run([*cli, *args], cwd=work, capture_output=True, text=True, timeout=15)
            assert bad.returncode == 2 and not bad.stdout and "invalid_argument" in bad.stderr, bad
        version = output("--version").split()[1]
        empty = {
            "cli_version": version, "daemon": "online", "semantic_search": False,
            "portal": origin + "/", "mcp": origin + "/mcp", "baboon_http": origin + "/api/",
            "baboon_ws": f"ws://127.0.0.1:{cli[2]}/api/ws",
            "projects": {"registered": 0, "readable": 0}, "counts_complete": True,
            "counts": {"open_root_tasks": 0, "open_decisions": 0, "running_flows": 0},
        }
        assert json.loads(output("--json", "status")) == empty
        text = output("status")
        for name in ("portal", "mcp", "baboon_http", "baboon_ws"):
            assert empty[name] in text.split(), text
        assert "0 of 0 readable" in text and "Partial" not in text
        check_status_errors(binary, origin)

        added = output("init", "--key", "HOME")
        added = output("project", "add", "--key", "HOME")
        assert added == added
        added = output("project", "add", ".", "--json")
        assert json.loads(output("--project", ".", "init", "--json")) == json.loads(
            added)
        second = work / "--json"
        second.mkdir()
        added = output("project", "add", str(second), "--json")
        assert output("init", "--json", "--", "--json") == added
        assert len(output("project", "list").splitlines()) == 2
        task = json.loads(output("task", "add", "--type", "task", "--title", "Root", "--json"))["id"]
        child = json.loads(output("task", "add", "--parent", task, "--type", "task",
                                  "--title", "Child", "--json"))["id"]
        output("flow", "start", child)
        output("task", "add", "--type", "decision", "--parent", child, "--title", "Go?")
        full = json.loads(output("status", "--json"))
        assert full["counts_complete"] and full["projects"] == {"registered": 2, "readable": 2}
        assert full["counts"] == {"open_root_tasks": 1, "open_decisions": 1, "running_flows": 1}, full
        assert "Needs you" in output() and "Needs you" in output("project", "status", "--all")
        second.rename(root / "hidden")
        partial = json.loads(output("status", "--json"))
        assert partial["projects"] == {"registered": 2, "readable": 1}
        assert partial["counts"] == full["counts"] and not partial["counts_complete"]
        assert "Partial workspace" in output("status")
        work.rename(root / "hidden-work")
        work = root
        unavailable = json.loads(output("status", "--json"))
        assert unavailable["projects"] == {"registered": 2, "readable": 0}
        assert unavailable["counts"] is None and not unavailable["counts_complete"]
        text = output("status")
        assert "counts unavailable" in text and "Open root tasks" not in text


def check_status_errors(binary, origin):
    request = Request(origin + "/api/ProjectService/projectStatus", data=b'{"all":true,"limit":"1"}',
                      headers={"Content-Type": "application/json"})
    with urlopen(request, timeout=15) as reply:
        page = json.load(reply)
    assert page["more"]["reviews"] is False
    imports = []

    class Stub(BaseHTTPRequestHandler):
        def log_message(self, *args):
            pass

        def do_POST(self):
            self.rfile.read(int(self.headers["Content-Length"]))
            if self.path == "/cli/project/import":
                imports.append(self.path)
            if self.path == "/api/StatusService/settings":
                code, body = 200, {"semanticSearch": True}
            else:
                code, body = response
            if code is None:
                return
            self.send_response(code)
            self.send_header("Content-Type", "application/json")
            self.end_headers()
            self.wfile.write(body if isinstance(body, bytes) else json.dumps(body).encode())

    with ThreadingHTTPServer(("127.0.0.1", 0), Stub) as server:
        thread = Thread(target=server.serve_forever)
        thread.start()
        try:
            command = [binary, "status", "--port", str(server.server_port), "--json"]
            response = (200, page)
            assert json.loads(subprocess.check_output(command, timeout=15))["semantic_search"]
            response = (503, {"code": "project_unavailable", "message": "Unavailable", "fix": "Restore it"})
            bad = subprocess.run(command, capture_output=True, text=True, timeout=15)
            assert bad.returncode == 2 and not bad.stdout, bad
            assert bad.stderr == "project_unavailable: Unavailable\nRestore it\n", bad
            command = [binary, "--port", str(server.server_port), "project", "import", "snapshot"]
            for response, message in [
                ((409, {"code":"conflict","message":"Conflict","fix":"Retry."}), "conflict: Conflict\nRetry.\n"),
                ((503, b""), "HTTP 503 Service Unavailable"),
                ((400, b"invalid"), "HTTP 400 Bad Request"),
                ((None, None), "Import outcome unknown"),
            ]:
                imports.clear()
                bad = subprocess.run(command, capture_output=True, text=True, timeout=15)
                assert bad.returncode == 2 and not bad.stdout and message in bad.stderr, bad
                assert "daemon_unreachable" not in bad.stderr and len(imports) == 1
        finally:
            server.shutdown()
            thread.join()


def check_task_pages(cli, api, project):
    project.mkdir()
    api.call("project_add", project, key="PAG")
    created = [api.add_task(project, f"Page {i}", "") for i in range(65)]

    def output(*args):
        result = subprocess.run([*cli, "task", *args], cwd=project, capture_output=True,
                                timeout=15, check=True)
        assert not result.stderr, result
        return result.stdout

    page = json.loads(output("list", "--json"))
    assert page["next_cursor"] and 0 < len(page["items"]) < len(created)
    ordered = [item["id"] for item in page["items"]]
    seen = set()
    while cursor := page["next_cursor"]:
        assert cursor not in seen and len(ordered) < len(created)
        seen.add(cursor)
        page = json.loads(output("list", "--json", "--cursor", cursor))
        assert page["items"]
        ordered.extend(item["id"] for item in page["items"])
    assert len(set(created)) == len(created) and sorted(ordered) == sorted(created)
    lines = output("list").decode().splitlines()
    assert [line.split()[0] for line in lines] == ordered
    token = None
    for start in (0, 2):
        flags = ["--cursor", token] if token else []
        lines = output("list", "--limit", "2", *flags).decode().splitlines()
        assert [line.split()[0] for line in lines[:-1]] == ordered[start:start + 2]
        prefix, separator, next_token = lines[-1].partition("Next cursor: ")
        assert not prefix and separator and next_token and next_token != token
        token = next_token

    for first in ("abc", "ab\n", "界"):
        task = api.add_task(project, "Long description", "x" * 4096 + first + "def")
        detail = json.loads(output("show", task, "--json"))
        part, = detail["continuations"]
        assert part["field"] == "/desc" and part["offset"] == 4096
        read = ("read", task, "--limit", "3", "--cursor")
        page = json.loads(output(*read, part["cursor"], "--json"))
        token = page["next_cursor"]
        assert token and page == {"project": str(project), "task_id": task, "text": first,
                                  "eof": False, "next_cursor": token}, page
        chunk = subprocess.run([*cli, "task", *read, part["cursor"]], cwd=project,
                               capture_output=True, timeout=15, check=True)
        assert chunk.stdout == first.encode() and chunk.stderr == f"Next cursor: {token}\n".encode()
        assert output(*read, token) == b"def"


def check_workspace_output(cli, api, root):
    author = {"kind":"owner"}
    for parent in ("A", "B"):
        project = root / parent / "owner's work"
        project.mkdir(parents=True)
        api.call("project_add", project, key="LABEL")
        task = api.add_task(project, "Distinct", "")
        api.call("flow_start", project, task=task, author=author)

    def output(*args):
        return subprocess.check_output([*cli, *args], cwd=root, text=True, timeout=15)

    timeline = api.send("tools/call", {"name":"timeline", "arguments":{"all":True, "event":["created"]}})
    search = ("search", "query", "--all", "--mode", "exact", "Distinct")
    until(lambda: json.loads(output(*search, "--json"))["items"], lambda items: len(items) >= 2,
          "The workspace tasks were not indexed", timeout=15, interval=.05)
    for text in (output("flow", "list", "--all"), output(*search), timeline["content"][0]["text"]):
        for parent in ("A", "B"):
            assert f"{parent}/owner's work" in text, text
    first = output("flow", "list", "--all", "--limit", "1")
    assert first.startswith(str(root) + "/"), first

    payload = "x" * 4096 + "界\n"
    api.call("task_note", project, task=task, text=payload, author=author)
    api.call("flow_await", project, task=task, reason="Review", checkpoint=payload, wait_key=payload, author=author)
    decision = api.add_task(project, "Approve?", "", parent=task, kind="decision", options=[payload, "Wait"])
    for args, fields in [
        (("task", "log", task, payload), ["/text"]),
        (("task", "show", task), ["/notes"]),
        (("task", "show", decision), ["/options"]),
        (("flow", "status", task), ["/checkpoint", "/wait/key"]),
        (("task", "history", task), ["/text", "/checkpoint", "/wait_key", "/note/text"]),
    ]:
        lines = output("--project", str(project), *args).splitlines()
        hints = [line.split(" with ") for line in lines if line.startswith("Continue ")]
        assert [label for label, _ in hints] == [f"Continue {field}" for field in fields], lines
        for label, hint in hints:
            command = shlex.split(hint)
            assert command[:-1] == ["ori", *cli[1:], "--project", str(project), "task", "read", args[2], "--cursor"]
            chunks = []
            while True:
                part = subprocess.run([cli[0], *command[1:]], cwd=root, capture_output=True, timeout=15, check=True)
                chunks.append(part.stdout)
                if not part.stderr:
                    break
                prefix, token = part.stderr.decode().strip().split(": ")
                assert prefix == "Next cursor" and token and token != command[-1] and len(chunks) < 3
                command[-1] = token
            text = b"".join(chunks).decode()
            if label == "Continue /notes":
                assert json.loads(text)[0]["text"] == payload
            elif label == "Continue /options":
                assert json.loads(text) == [payload, "Wait"]
            else:
                assert text == "界\n"
    history = api.send("tools/call", {"name":"task_history", "arguments":{"project":str(project), "task":task}})
    summary = history["content"][0]["text"]
    assert "task_read" in summary and "--port" not in summary


def history_timestamp(instant, at):
    seconds = at - int(instant.timestamp())
    if seconds < 60:
        return instant.strftime("%-d %b %Y %H:%M (just now)")
    if seconds < 3600:
        age = f"{seconds // 60} min"
    elif seconds < 86400:
        age = f"{seconds // 3600} h"
    else:
        age = f"{seconds // 86400} d"
    return instant.strftime("%-d %b %Y %H:%M") + f" ({age} ago)"


def check(binary, root):
    check_status(binary, root)
    with ExitStack() as stack:
        project = root / "work"
        project.mkdir()
        cli = start(stack, binary, root / "registry", os.environ)

        def run(*args, cwd=project, **opts):
            return subprocess.run([*cli, *args], cwd=cwd, text=True, capture_output=True, timeout=15, **opts)

        def output(*args, **opts):
            result = run(*args, **opts)
            assert result.returncode == 0, (args, result.stderr)
            assert result.stderr == "", result.stderr
            return result.stdout

        assert output() == ("Needs you\n0 projects, 0 open tasks, 0 open decisions\n"
                            "Register a project with ori project add PATH.\n")
        added = output("project", "add", "--key", "UX")
        assert json.loads(output("project", "resolve", str(project), "--json")) == {"root": str(project.resolve()), "registered": True}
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
        wide = subprocess.check_output([binary, *command[1:]], cwd=project, text=True, timeout=15)
        assert "No matches in registered projects." in wide and prefix not in wide, wide
        for command in (("project", "status"), ("mcp", "call", "project_status", "{}")):
            missing = run("--project", str(root / "missing"), *command)
            assert missing.returncode == 2 and not missing.stdout, missing
            assert missing.stderr.startswith("unregistered_project:") and "ori project add PATH" in missing.stderr, missing
        raw = json.loads(output("task", "add", "--type", "task", "--title", "Publish checks", "--json"))
        task = raw["id"]
        for ancestor in (root, *root.parents):
            assert not (ancestor / ".ori" / "ledger.db").exists(), f"test root is inside a project: {ancestor}"
        sub = project / "src" / "deep"
        sub.mkdir(parents=True)
        listed = output("task", "list", cwd=sub)
        assert task in listed and "Publish checks" in listed, listed
        assert json.loads(output("project", "status", "--json", cwd=sub))["project"] == str(project)
        assert output("--project", str(sub), "task", "list") == output("task", "list")
        assert json.loads(output("mcp", "call", "project_status", "{}", cwd=sub))["project"] == str(project)
        nothing = output("search", "query", "--mode", "exact", "zzq-none", cwd=sub)
        assert "No matches in work." in nothing.splitlines() and "deep" not in nothing, nothing
        outside = run("--project", str(root), "project", "status")
        assert outside.returncode == 2 and not outside.stdout, outside
        assert outside.stderr.startswith("unregistered_project:") and "ori project add PATH" in outside.stderr, outside
        imported = run("project", "import", str(root / "snapshot"), cwd=sub)
        assert imported.returncode == 2 and not imported.stdout, imported
        assert imported.stderr.startswith("unregistered_project:"), imported
        inner = project / "inner"
        (inner / ".ori").mkdir(parents=True)
        (inner / ".ori" / "ledger.db").write_bytes(b"")
        refused = run("task", "add", "--type", "task", "--title", "X", cwd=inner)
        assert refused.returncode == 2 and not refused.stdout, refused
        assert refused.stderr.startswith("unregistered_project:") and "inner" in refused.stderr, refused
        other = json.loads(output("task", "add", "--type", "task", "--title", "Subtree witness", "--json"))["id"]
        until(lambda: output("search", "query", "--mode", "exact", "Subtree witness"),
              lambda result: other in result, "The sibling task was not indexed", timeout=10, interval=.05)
        scoped = output("search", "query", "--mode", "exact", "--task", task, "--active-only",
                        "--limit", "3", "--verbose", "Subtree witness")
        assert f"No matches in {task} and its descendants in work." in scoped.splitlines(), scoped
        widened = shlex.split(next(line.removeprefix(prefix) for line in scoped.splitlines() if line.startswith(prefix)))
        assert "--active-only" in widened and "--verbose" in widened and widened[widened.index("--limit") + 1] == "3"
        assert other in subprocess.check_output([binary, *widened[1:]], cwd=project, text=True, timeout=15)
        filters = ("--field", "description", "--field", "title", "--type", "task",
                   "--status", "planned", "--status", "blocked", "--archived=false")
        compact = json.loads(output("search", "query", "Subtree witness", "--json", *filters))
        match, = compact["items"]
        assert match["task"] == other and match["field"] == "title" and match["text"] == "Subtree witness"
        assert "snippet" not in match and "project" not in match and "coverage" not in compact
        verbose = json.loads(output("search", "query", "Subtree witness", "--json", "--verbose", *filters))
        assert "ancestors" in verbose["items"][0] and "ancestors" not in match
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
        preview, = json.loads(output("task", "decisions", task, "--open", "--json"))["items"]
        assert preview["option_previews"][0] == {"label":"Publish", "truncated":False}
        assert not json.loads(output("timeline", "--groups=", "--json"))["items"]
        assert "[Open]" in decisions and "Asked by Owner on " in decisions, decisions
        dashboard = output()
        assert "1 project, 1 open task, 1 open decision\n" in dashboard, dashboard
        sections = [dashboard.index(label) for label in ("Decisions waiting", "Needs input", "Recent changes")]
        assert sections == sorted(sections) and task in dashboard and decision in dashboard, dashboard
        output("task", "answer", decision, "2", "--reason", "Wait for review")
        shown = output("task", "show", decision)
        assert "[Answered]" in shown, shown
        assert "2. Wait (chosen)" in shown and "(recommended)" not in shown
        assert "Answer: Wait\nAnswered by: Owner\nReason: Wait for review\n" in shown, shown
        output("task", "reopen", decision, "--reason", "Review again")
        assert "1. Publish (recommended)" in output("task", "show", decision)
        output("task", "answer", decision, "--answer", "Postpone")
        shown = output("task", "show", decision)
        assert "Answer: Postpone" in shown and "(chosen)" not in shown and "(recommended)" not in shown
        output("task", "note", task, "-", input="Unicode 界")
        assert "Note from Owner: Unicode 界\n" in output("task", "show", task)
        output("task", "log", task, "Time witness")
        log = json.loads(output("timeline", "--task", task, "--event", "log", "--json"))["items"][0]
        instant = datetime.fromisoformat(log["recorded_at"].replace("Z", "+00:00"))
        for _ in range(2):
            display_time = history_timestamp(instant, int(time.time()))
            history = output("task", "history", task)
            if display_time == history_timestamp(instant, int(time.time())):
                break
        else:
            raise AssertionError("The displayed age changed during both history reads")
        assert "Note added  Unicode 界" in history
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
        assert rows["unavailable"] == []
        assert str(project) in output("task", "projects", task, "--all")
        ordered = json.loads(output("task", "list", "--all", "--project-order", str(project), "--limit", "1", "--json"))
        assert ordered["items"][0]["project"] == str(project)
        matches = json.loads(output("task", "list", "--words", "checks publish", "--json"))
        assert [row["id"] for row in matches["items"]] == [task], matches
        assert not json.loads(output("task", "list", "--root", "--attention", "in_progress_roots", "--json"))["items"]
        assert not json.loads(output("flow", "list", "--attention", "waiting", "--json"))["items"]
        assert {"severity", "assignee", "blocks", "blocks_count"} <= rows["items"][0].keys()
        output("task", "update", task, "--next", "Review the report")
        root, = (r for r in json.loads(output("project", "status", "--json"))["items"] if r["id"] == task)
        assert root["next"] == "Review the report", root
        nested = json.loads(output("timeline", "--task", task, "--descendants", "--json"))
        assert {r["task_id"] for r in nested["items"]} == {task, decision}
        assert {r["task_title"] for r in nested["items"]} == {"Publish checks", "Proceed?"}
        context = json.loads(output("task", "list", "--type", "decision", "--view", "all", "--tree-context", "--json"))
        assert [(r["id"], r.get("context")) for r in context["items"]] == [(task, True), (decision, False)], context
        assert not json.loads(output("task", "links", task, "--json"))["items"]
        origin = output("task", "show", task, "--json")
        assert json.loads(origin)["branch_counts"]["tasks"] == 2
        assert json.loads(origin)["id"] == task and "Note from" not in origin
        read_end, write_end = os.pipe()
        os.close(read_end)
        try:
            result = subprocess.run([*cli, "mcp", "tools"], stdout=write_end, stderr=subprocess.PIPE, timeout=15)
        finally:
            os.close(write_end)
        assert result.returncode == 0 and not result.stderr, result
        mcp = Mcp(cli)
        author = {"kind":"owner"}
        assert "More available" not in output("project","status","--limit","1")
        witnesses = []
        for index in range(51):
            created = mcp.call("task_add",project,type="task",title=f"PageWitness {index}",
                               status="blocked",lens="tests",author=author)
            witnesses.append((created["id"], str(index)))
            mcp.call("flow_start",project,task=created["id"],author=author)
        for limit, more in [(50, True), (51, False)]:
            args = ("project", "status", "--limit", str(limit))
            summary = json.loads(output(*args, "--json"))
            assert summary["more"]["blocked"] == summary["more"]["reviews"] == more
            assert ("More available" in output(*args).splitlines()) == more
            reply = mcp.send("tools/call", {"name":"project_status",
                             "arguments":{"project":str(project), "limit":limit}})
            flags = reply["structuredContent"]["more"]
            assert flags["blocked"] == flags["reviews"] == more
            assert ("More available" in reply["content"][0]["text"].splitlines()) == more
        for flag, arg in (("--limit","1"), ("--cursor","opaque")):
            failure = run("flow", "status", task, flag, arg)
            assert failure.returncode and "unknown option" in failure.stderr
        assert "YYYY-MM-DDTHH:MM:SSZ" in output("flow","budget","adopt","--help")
        query = ("search","query","PageWitness","--mode","exact")
        until(lambda: json.loads(output(*query, "--json", "--limit", "100"))["items"],
              lambda items: len(items) == 51, timeout=15, interval=.05)
        for args in (("flow","list"), query):
            first = output(*args)
            cursor = first.split("Next cursor: ")[1].strip()
            assert cursor
            remaining = output(*args, "--cursor", cursor, "--limit", "100")
            assert "PageWitness" in remaining and "Next cursor:" not in remaining
            pattern = r"(UX-T-\d+)  (?:\[running\]  |Title:1\n  )PageWitness (\d+)\n"
            found = re.findall(pattern, first) + re.findall(pattern, remaining)
            assert sorted(found) == sorted(witnesses), found
            assert "Next cursor:" in output(*args, "--limit", "1")
        revisions = []
        page = json.loads(output("project", "status", "--limit", "1", "--json"))
        assert page["next_cursor"] and "Next cursor:" not in output("project", "status", "--limit", "1")
        more = json.loads(output("project", "status", "--limit", "1", "--cursor", page["next_cursor"], "--json"))
        assert more["items"][0]["id"] != page["items"][0]["id"]
        for index in range(21):
            guard = ("--if-revision", str(revisions[0])) if revisions else ()
            link = output("artifact", "link", f"https://example.org/{index}", "--name", "Report", *guard, "--json")
            revisions.insert(0, json.loads(link)["revision"])
        def versions(text):
            return [int(line.split()[1]) for line in text.splitlines() if line.startswith("Revision ")]
        show = ("artifact", "show", "Report")
        assert "Next cursor:" not in output(*show) and not versions(output(*show))
        first = output(*show, "--versions")
        assert versions(first) == revisions[:20] and "  Owner" in first, first
        rest = output(*show, "--versions", "--cursor", first.split("Next cursor: ")[1].strip())
        assert versions(rest) == revisions[20:] and "Next cursor:" not in rest, rest
        assert versions(output(*show, "--versions", "--limit", "2")) == revisions[:2]
        for flag, arg in (("--limit", "1"), ("--cursor", "opaque")):
            refused = run(*show, flag, arg)
            assert refused.returncode == 2 and "requires versions=true" in refused.stderr, refused
        payload = "ByteWitness " + "界" * 4000
        output("task","update",task,"--desc",payload)
        hits = until(lambda: json.loads(output("search", "query", "ByteWitness", "--mode", "exact", "--json"))["items"],
                     bool, timeout=15, interval=.05)
        read = ("search","read",hits[0]["hit"],"--offset","0")
        first = json.loads(output(*read,"--json"))
        chunk = run(*read)
        assert chunk.returncode == 0 and chunk.stdout == first["text"]
        offset = first["next_offset"]
        assert len(chunk.stdout.encode()) == offset and chunk.stderr == f"Next offset: {offset}\n"
        assert chunk.stdout + output("search","read",hits[0]["hit"],"--offset",str(offset)) == payload
        check_task_pages(cli, mcp, project.with_name("pagination"))
        check_workspace_output(cli, mcp, project.parent)
    for command in (("project","list"), ("mcp","tools"), ("status", "--json"), ("project","import","snapshot")):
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
