"""Check errors returned to actual MCP and HTTP callers of a private daemon."""
from contextlib import ExitStack
import json
import os
from pathlib import Path
import runpy
import subprocess
import sys
import tempfile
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
            assert refusal.model_dump(exclude={"detail"}) == expected, (tool, body, expected)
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
        assert not errors, errors


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
