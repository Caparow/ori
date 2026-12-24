"""Check errors returned to actual MCP and HTTP callers of a private daemon."""
from contextlib import ExitStack
import json
import os
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile
from urllib.parse import urlencode
from urllib.request import Request, urlopen
from ori_api.ori.api.Failure import Failure
from ori_api.ori.api.ProjectService_Client import ProjectServiceClient
from ori_api.ori.api.projectservice.projectstatus.In import In as ProjectStatus
from support.rpc import client, post

support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))


def verify(binary, root):
    with ExitStack() as stack:
        cli = support["start"](stack, str(binary), root / "registry", os.environ)
        mcp = support["Mcp"](cli)
        url = "http://127.0.0.1:" + cli[2]
        project = root / "registered"
        unknown = root / "unregistered"
        for p in (project, unknown):
            p.mkdir()
        for ancestor in (root, *root.parents):
            assert not (ancestor / ".ori" / "ledger.db").exists(), f"test root is inside a project: {ancestor}"
        sub = project / "sub"
        nested = project / "nested"
        for p in (sub, nested / "x"):
            p.mkdir(parents=True)
        support["invoke"](cli, project, "project", "add")

        errors = []
        status, error = post(url, "ProjectService/projectStatus", {"project": str(unknown)})
        if status != 404 or error.get("code") != "unregistered_project" or "ori project add" not in error.get("fix",""):
            errors.append(("unregistered", status, error))
        status, error = post(url, "ProjectService/doesNotExist", {"project": str(project)})
        if status != 404 or error != "Unknown method":
            errors.append(("unknown route", status, error))
        data = client(url, ProjectServiceClient).projectStatus_json(ProjectStatus(
            project=str(project) + "/", all=None, cursor=None, limit=None, priorities=None))
        assert data.project == str(project), data
        status, body = post(url, "ProjectService/projectStatus", {"project": str(sub)})
        assert status == 200 and body["project"] == str(project), (status, body)
        subtask = mcp.call("task_add", sub, type="task", title="From sub", author={"kind":"owner"})
        assert mcp.call("task_show", project, task=subtask["id"])["title"] == "From sub"
        body = b"u" * 600000
        query = urlencode({"project": str(sub), "name": "webup", "filename": "webup.bin"})
        sent = Request(f"{url}/admin/api/artifacts/upload?{query}", data=body, method="POST",
                       headers={"Content-Type": "application/octet-stream", "Origin": url})
        with urlopen(sent, timeout=20) as reply:
            assert reply.status == 200, reply.status
        stored = mcp.call("artifact_show", project, name="webup")
        assert stored["size"] == len(body), stored
        mcp.call("project_add", nested)
        assert mcp.call("project_status", nested / "x")["project"] == str(nested)
        status, error = post(url, "TaskService/taskList", {"project": str(project), "cursor": "garbage"})
        if status != 400 or error.get("code") != "cursor_invalid" or not error.get("fix"):
            errors.append(("invalid cursor", status, error))
        result = mcp.send("tools/call", {"name":"project_status","arguments":{"project":str(unknown)}})
        mcp_error = result.get("structuredContent",{})
        if mcp_error.get("code") != "unregistered_project" or not mcp_error.get("fix"):
            errors.append(("MCP unregistered", result))
        opts = {"type":"task", "title":"Initial", "author":{"kind":"owner"}}
        created = mcp.call("task_add", project, **opts)
        updated = mcp.call("task_update", project, author={"kind":"owner"}, task=created["id"], title="New title")
        conflict = mcp.call("task_update", project, author={"kind":"owner"}, task=created["id"], title="Older edit",
                            if_revision=created["revision"], error="conflict")
        assert conflict["fix"] and conflict["detail"]["current_revision"] == updated["revision"], conflict
        assert conflict["detail"]["changed_fields"] == ["title"], conflict

        def failure(tool, path, code, message, *, detail=None, wire_detail=None, fix=None, wire=None, **args):
            payload = args if wire is None else wire
            status, body = post(url, path, {"project": str(project), **payload})
            expected = {"code": code, "message": message, "fix": fix or {
                "invalid_argument": "Check the operation's arguments and allowed values.",
                "conflict": "Reload the current data and compare it with your changes before retrying.",
            }.get(code, "Inspect the current project state before retrying.")}
            assert status == (400 if code == "invalid_argument" else 409), (tool, status, body)
            refusal = Failure.model_validate(body)
            assert refusal.model_dump(exclude={"detail", "cause"}) == expected, (tool, body, expected)
            assert refusal.cause is None, (tool, body)
            actual = refusal.detail.model_dump(exclude_none=True) if refusal.detail else None
            assert actual == wire_detail, (tool, actual, wire_detail)
            if detail is not None:
                expected["detail"] = detail
            assert mcp.call(tool, project, error=code, **args) == expected, tool

        task = created["id"]
        started = mcp.call("flow_start", project, author={"kind":"owner"}, task=task)
        flow = {"author": opts["author"], "task": task}
        failure("flow_start", "FlowService/flowStart", "invalid_transition", "flow_start from running", **flow)
        failure("flow_pause", "FlowService/flowPause", "conflict", "The revision changed.",
                **flow, if_revision=created["revision"], wire={**flow, "ifRevision": created["revision"]},
                wire_detail={"currentRevision": started["revision"]},
                detail={"current_revision": started["revision"], "changed_fields": None})
        mcp.call("flow_budget_adopt", project, author={"kind":"owner"}, task=task, used=0, cap=1)
        mcp.call("flow_pass_reserve", project, author={"kind":"owner"}, task=task, key="first", assignment="Review")
        failure("flow_close", "FlowService/flowClose", "open_passes", "unfinished pass", fix="Finish the active pass first.",
                author={"kind":"owner"}, task=task, outcome="Done")
        failure("flow_pass_assert_idle", "FlowService/flowPassAssertIdle", "open_passes", "unfinished passes", task=task,
                wire_detail={"passes": [{"key": "first", "taskId": task}], "total": 1},
                detail={"passes": [{"key": "first", "task_id": task}], "total": 1})
        failure("flow_pass_reserve", "FlowService/flowPassReserve", "budget_exhausted", "owner cap reached",
                author={"kind":"owner"}, task=task, key="second", assignment="Review")
        expired = mcp.call("task_add", project, **dict(opts, title="Expired"))["id"]
        mcp.call("flow_start", project, author={"kind":"owner"}, task=expired)
        mcp.call("flow_budget_adopt", project, author={"kind":"owner"}, task=expired, used=0, deadline="2000-01-01T00:00:00Z")
        failure("flow_pass_reserve", "FlowService/flowPassReserve", "deadline_reached", "owner deadline reached",
                author={"kind":"owner"}, task=expired, key="late", assignment="Review")

        # project_add refusals: a relative path fails argument validation; a nonexistent path or a file is not a
        # directory to register. The same envelope reaches HTTP, MCP and the CLI.
        relative_fix = "Give an absolute path."
        directory_fix = "Give the absolute path of an existing directory."
        missing, regular = root / "missing", root / "regular-file"
        regular.write_text("not a directory\n")
        def refused_registration(path, fix):
            status, body = post(url, "ProjectService/projectAdd", {"project": str(path)})
            assert (status, body.get("code"), body.get("fix")) == (400, "invalid_argument", fix), (path, status, body)
            value = mcp.call("project_add", path, error="invalid_argument")
            assert value["fix"] == fix and value["message"] == body["message"], (path, value)
            return body

        under_file = regular / "sub"
        for path in (missing, regular, under_file):
            assert str(path) in refused_registration(path, directory_fix)["message"], path
        # The CLI resolves a relative path against its working directory, so only the absolute cases are asserted.
        for path in (missing, regular, under_file):
            result = subprocess.run([*cli, "project", "add", str(path)], cwd=root, text=True, capture_output=True,
                                    timeout=15)
            assert result.returncode != 0, (path, result.stdout)
            assert result.stderr.startswith("invalid_argument: ") and directory_fix in result.stderr, (path, result.stderr)
            assert str(path) in result.stderr, (path, result.stderr)
        # A typed refusal from CLI argument validation keeps its own fix instead of the generic --help fix.
        result = subprocess.run([*cli, "task", "move", "X-T-1", "--project", str(project), "--to-project", "rel",
                                 "--owner"], cwd=root, text=True, capture_output=True, timeout=15)
        assert result.returncode != 0, result.stdout
        assert result.stderr.startswith("invalid_argument: ") and relative_fix in result.stderr, result.stderr
        assert "Use --help" not in result.stderr, result.stderr

        decision = dict(opts, type="decision", title="Choose", options=["A"])
        question = mcp.call("task_add", project, **decision)
        failure("task_reopen", "TaskService/taskReopen", "conflict", "question already open", author={"kind":"owner"}, task=question["id"])
        answer = {"task": question["id"], "author": opts["author"]}
        failure("task_answer", "DecisionService/taskAnswer", "invalid_argument", "select one of the listed options",
                **answer, answer=2, wire={**answer, "answer": {"Choice": {"option": 2}}})
        edited = mcp.call("task_update", project, author={"kind":"owner"}, task=question["id"], title="New question")
        failure("task_answer", "DecisionService/taskAnswer", "conflict", "The revision changed.", **answer, answer=1,
                if_revision=question["revision"],
                wire={**answer, "answer": {"Choice": {"option": 1}}, "ifRevision": question["revision"]},
                wire_detail={"currentRevision": edited["revision"], "changedFields": ["title"]},
                detail={"current_revision": edited["revision"], "changed_fields": ["title"]})
        refused_registration("relative/project", relative_fix)

        lost = root / "lost-ledger"
        lost.mkdir()
        support["invoke"](cli, lost, "project", "add")
        (lost / ".ori").rename(root / "moved-ledger")
        for service, tool, route in (("ProjectService", "project_status", "projectStatus"),
                                     ("TaskService", "task_list", "taskList")):
            status, body = post(url, f"{service}/{route}", {"project": str(lost)})
            if status != 503 or body.get("code") != "project_unavailable":
                errors.append(("missing ledger folder", route, status, body))
            if mcp.call(tool, lost, error="project_unavailable").get("code") != "project_unavailable":
                errors.append(("missing ledger folder MCP", tool))
        status, body = post(url, "ProjectService/projectStatus", {"all": True})
        entry = [p for p in body.get("projects", []) if p.get("project") == str(lost)]
        if status != 200 or len(entry) != 1 or entry[0].get("error", {}).get("code") != "project_unavailable":
            errors.append(("missing ledger folder workspace", status, body))
        assert not (lost / ".ori").exists(), "a read recreated the ledger folder"
        check_damaged_ledgers(binary, root, errors)
        check_unreachable_folders(binary, root, errors)
        assert not errors, errors


CORRUPT_LEDGER_BYTES = 8192


def corrupt_ledger(ledger):
    ledger.write_bytes(b"\x5a" * CORRUPT_LEDGER_BYTES)
    for suffix in ("-wal", "-shm"):
        Path(str(ledger) + suffix).unlink(missing_ok=True)


def check_unreachable_folders(binary, root, errors):
    """A registered project whose folder is gone or unreadable answers project_unavailable in every scope."""
    home = root / "unreachable-registry"
    gone = root / "gone"
    blocked_parent = root / "blocked"
    blocked = blocked_parent / "project"
    nested = root / "nested-denied"
    source = root / "move-source"
    target = root / "move-target"
    author = {"kind": "owner"}
    locked = root / "locked-ledger"
    for directory in (gone, blocked, nested / "sub" / "deep", source, target, locked):
        directory.mkdir(parents=True)
    with ExitStack() as first:
        cli = support["start"](first, str(binary), home, os.environ)
        mcp = support["Mcp"](cli)
        for directory in (gone, blocked, nested, source, target, locked):
            support["invoke"](cli, directory, "project", "add")
        moved = mcp.call("task_add", source, type="task", title="Moved", author=author)["id"]
    shutil.rmtree(gone)
    sub_data = nested / "sub" / ".ori"
    sub_data.mkdir()
    corrupt_ledger(target / ".ori" / "ledger.db")
    restricted = os.geteuid() != 0
    if restricted:
        blocked_parent.chmod(0)
        sub_data.chmod(0)
        (locked / ".ori").chmod(0)
    try:
        with ExitStack() as second:
            cli = support["start"](second, str(binary), home, os.environ)
            mcp = support["Mcp"](cli)
            url = "http://127.0.0.1:" + cli[2]
            requests = [("gone", gone)]
            if restricted:
                requests += [("blocked parent", blocked), ("denied subdirectory", nested / "sub" / "deep")]
            for name, path in requests:
                for route in ("ProjectService/projectStatus", "TaskService/taskList"):
                    status, body = post(url, route, {"project": str(path)})
                    if status != 503 or body.get("code") != "project_unavailable":
                        errors.append(("unreachable folder", name, route, status, body))
                    if name == "gone":
                        single_gone = body
                try:
                    mcp.call("task_list", path, error="project_unavailable")
                except AssertionError as failure:
                    errors.append(("unreachable folder MCP", name, failure.args))
            status, body = post(url, "ProjectService/projectStatus", {"all": True})
            rows = {p.get("project"): p for p in body.get("projects", [])}
            for name, path in (("gone", gone), *((("blocked parent", blocked),) if restricted else ())):
                if status != 200 or rows.get(str(path), {}).get("error", {}).get("code") != "project_unavailable":
                    errors.append(("unreachable folder workspace", name, status, body))
            row_error = rows.get(str(gone), {}).get("error", {})
            if (row_error.get("message"), row_error.get("fix")) != (single_gone.get("message"), single_gone.get("fix")):
                errors.append(("missing folder reads differently per scope", single_gone, row_error))
            for scope, failure in (("single", single_gone), ("row", row_error)):
                cause = failure.get("cause")
                if not cause or not failure.get("message", "").endswith(cause) or str(gone) not in cause:
                    errors.append(("unreachable error without its cause", scope, failure))
            if restricted:
                cause = rows.get(str(blocked), {}).get("error", {}).get("cause")
                if not cause:
                    errors.append(("unreachable row without its cause", rows.get(str(blocked))))
            unregistered_error = post(url, "ProjectService/projectStatus", {"project": str(root / "never-registered")})[1]
            if unregistered_error.get("cause") is not None:
                errors.append(("cause on an unrelated error", unregistered_error))
            status, body = post(url, "TaskService/taskMove", {
                "project": str(source), "task": moved, "toProject": str(target), "author": author})
            if status != 503 or body.get("code") != "project_unavailable" or str(target) not in body.get("message", "") \
                    or str(source) in body.get("message", ""):
                errors.append(("move into a damaged ledger", status, body))
            for name, path in requests:
                status, body = post(url, "TaskService/taskAdd", {
                    "project": str(path), "type": "task", "title": "New", "author": author})
                if status != 503 or body.get("code") != "project_unavailable":
                    errors.append(("write to unreachable folder", name, status, body))
            destinations = [("gone", gone), ("denied ledger folder", locked)] if restricted else [("gone", gone)]
            for name, path in destinations:
                status, body = post(url, "TaskService/taskMove", {
                    "project": str(source), "task": moved, "toProject": str(path), "author": author})
                if status != 503 or body.get("code") != "project_unavailable" or str(source) in body.get("message", ""):
                    errors.append(("move into unreachable project", name, status, body))
            for name, path in requests + [("garbage", target)] + ([("denied ledger folder", locked)] if restricted else []):
                for command in (["task", "list"], ["task", "add", "--type", "task", "--title", "New", "--owner"]):
                    result = subprocess.run([*cli, *command, "--project", str(path)], capture_output=True, text=True, timeout=15)
                    text = result.stdout + result.stderr
                    if result.returncode == 0 or "project_unavailable" not in text:
                        errors.append(("CLI on unreachable project", name, command[:2], result.returncode, text))
    finally:
        blocked_parent.chmod(0o755)
        sub_data.chmod(0o755)
        (locked / ".ori").chmod(0o755)


def check_damaged_ledgers(binary, root, errors):
    """Corrupt and permission-denied ledgers answer project_unavailable on reads and writes."""
    home = root / "damaged-registry"
    projects = {"garbage": root / "garbage", "denied": root / "denied", "locked": root / "locked", "sealed": root / "sealed"}
    tasks = {}
    with ExitStack() as first:
        cli = support["start"](first, str(binary), home, os.environ)
        mcp = support["Mcp"](cli)
        for name, directory in projects.items():
            directory.mkdir()
            support["invoke"](cli, directory, "project", "add")
            tasks[name] = mcp.call("task_add", directory, type="task", title=name, author={"kind": "owner"})["id"]
    corrupt_ledger(projects["garbage"] / ".ori" / "ledger.db")
    denied = projects["denied"] / ".ori" / "ledger.db"
    locked = projects["locked"] / ".ori"
    sealed = projects["sealed"]
    if os.geteuid() == 0:
        del projects["denied"], projects["locked"], projects["sealed"]
    else:
        denied.chmod(0)
        locked.chmod(0)
        sealed.chmod(0)
    try:
        with ExitStack() as second:
            cli = support["start"](second, str(binary), home, os.environ)
            mcp = support["Mcp"](cli)
            url = "http://127.0.0.1:" + cli[2]
            author = {"kind": "owner"}
            for name, directory in projects.items():
                calls = (("ProjectService/projectStatus", {}), ("TaskService/taskList", {}),
                         ("ActivityService/timeline", {}),
                         ("TaskService/taskAdd", {"type": "task", "title": "New", "author": author}),
                         ("TaskService/taskUpdate", {"task": tasks[name], "title": "Renamed", "author": author}))
                for route, payload in calls:
                    status, body = post(url, route, {"project": str(directory), **payload})
                    if status != 503 or body.get("code") != "project_unavailable":
                        errors.append(("damaged ledger", name, route, status, body))
                if mcp.call("task_add", directory, type="task", title="New", author=author,
                            error="project_unavailable").get("code") != "project_unavailable":
                    errors.append(("damaged ledger MCP", name))
            status, body = post(url, "ProjectService/projectStatus", {"all": True})
            rows = {p.get("project"): p for p in body.get("projects", [])}
            for name, directory in projects.items():
                if status != 200 or rows.get(str(directory), {}).get("error", {}).get("code") != "project_unavailable":
                    errors.append(("damaged ledger workspace", name, status, body))
    finally:
        if denied.exists():
            denied.chmod(0o644)
        locked.chmod(0o755)
        sealed.chmod(0o755)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
