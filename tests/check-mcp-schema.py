"""Exercise advertised result schemas against replies from the running server."""
from contextlib import ExitStack
import os
from pathlib import Path
from support.fixture import seed
import sys
import tempfile
from jsonschema import Draft202012Validator

from support.daemon import start_daemon as start
from support.harness import Mcp
from support.schema import assert_conforms

def verify(binary, directory):
    with ExitStack() as stack:
        cli = start(stack, str(binary), directory / "registry", os.environ)
        rows = seed(cli, directory)
        mcp = Mcp(cli)
        declarations = mcp.send("tools/list", {})["tools"]
        tools = {tool["name"]: tool for tool in declarations}
        assert len(declarations) == len(tools)
        project = rows["project"]
        owner = {"kind":"owner"}
        mcp.call("task_link", project, author=owner, task=rows["root"], targets=[rows["phase"]], relation="relate")
        root = mcp.add_task(project, "Active root", "", status="in-progress")
        target = {"task": root, "if_revision": mcp.call("task_show", project, task=root)["revision"]}
        for name, args in [
            ("task_update_bulk", {"items": [target]}),
            ("task_update_bulk", {"items": [target], "assignee": "Pat", "reason": "Waiting"}),
            ("task_update_bulk", {"items": [target], "status": "blocked", "disposition": "completed"}),
            ("task_delete", {"items": []}),
            ("task_delete", {"items": [target], "dry_run": True, "snapshot": "old"}),
            ("task_delete", {"items": [target], "dry_run": True, "request_key": "ignored"}),
            ("task_delete", {"items": [{**target, "task_id": root}]}),
            ("task_delete", {"items": [{**target, "if_revision": "1"}]}),
            ("artifact_update", {"items": [{**target, "name": "notes"}]}),
            ("artifact_delete", {"items": [{"task": None, "name": "notes", "if_revision": 1}]}),
            ("artifact_delete", {"items": [{"name": "notes", "if_revision": 1}], "keep_current": "true"}),
        ]:
            schema = tools[name]["inputSchema"]
            Draft202012Validator.check_schema(schema)
            assert not Draft202012Validator(schema).is_valid({"project": project, "author": owner, **args})
            error = mcp.call(name, project, author=owner, error="invalid_argument", **args)
            assert error["fix"] and error["message"], (name, error)
            if args["items"] and "task_id" in args["items"][0]:
                assert "items[0]: unknown field task_id" in error["message"], error
        preview = mcp.send("tools/call", {"name": "task_delete", "arguments": {
            "project": project, "items": [target], "author": owner, "dry_run": True}})
        assert_conforms(tools["task_delete"], preview)
        assert preview["structuredContent"]["snapshot"] in preview["content"][0]["text"]
        assert "Dry run: true" in preview["content"][0]["text"]
        for name, request in [
            ("flow_start_pass", dict(used=0, key="first", assignment="Check", if_budget_revision=0)),
            ("flow_pass_advance", dict(key="first", outcome="Checked", next_key="second", assignment="Verify", next=None)),
        ]:
            args = dict(project=project, task=root, author=owner, **request)
            schema = Draft202012Validator(tools[name]["inputSchema"])
            schema.validate(args)
            for invalid in [dict(if_revision=1), dict(if_flow_revision=-1), dict(if_task_revision="1")]:
                assert not schema.is_valid({**args, **invalid})
                mcp.call(name, project, task=root, author=owner, **request, **invalid, error="invalid_argument")
            reply = mcp.send("tools/call", {"name": name, "arguments": args})
            assert_conforms(tools[name], reply)
            transition = reply["structuredContent"]
            assert transition["flow"] == mcp.call("flow_status", project, task=root)
            assert transition["receipt"]["task_revision"] == mcp.call("task_show", project, task=root)["revision"]
        waiting = mcp.add_task(project, "Waiting", "")
        mcp.call("flow_start", project, task=waiting, author=owner)
        mcp.call("flow_await", project, task=waiting, reason="Review", author=owner)
        reply = mcp.send("tools/call", {"name": "project_resolve", "arguments": {"directory": rows["project"]}})
        assert_conforms(tools["project_resolve"], reply)
        for name, args in [
            ("timeline", {"groups": []}),
            ("timeline", {"groups": ["decisions", "lifecycle"]}),
            ("recap", {"task": rows["root"], "descendants": True, "limit": 2}),
            ("task_list", {"parent": rows["phase"]}),
            ("task_list", {"parent": rows["phase"], "exclude_decisions": True}),
            ("task_decisions", {"task": rows["root"]}),
            ("task_show", {"task": rows["root"]}),
            ("task_context", {"task": rows["root"]}),
            ("task_context", {"task": root}),
            ("task_context", {"task": waiting}),
            ("search_query", {"text": "merge", "mode": "exact", "verbose": True}),
            ("task_projects", {"task": rows["root"]}),
            ("task_links", {"task": rows["root"]}),
            ("task_history", {"task": rows["root"], "limit": 2}),
            ("artifact_list", {"task": rows["root"]}),
            ("task_list", {"attention": "blocked"}),
            ("task_list", {"root": True, "attention": "in_progress_roots"}),
            ("task_list", {"text": rows["phase"], "tree_context": True}),
            ("task_list", {"words": rows["root"], "tree_context": True}),
            ("flow_list", {"attention": "waiting"}),
            ("project_status", {}),
        ]:
            reply = mcp.send("tools/call", {"name": name, "arguments": {"project": rows["project"], **args}})
            assert_conforms(tools[name], reply)
            value = reply["structuredContent"]
            if args == {"groups": []}:
                assert value["items"] == []
            elif "items" in value:
                assert value["items"], (name, args, value)
            elif name == "task_history":
                assert value["events"]
            elif name == "task_projects":
                assert value["projects"]
            if args.get("attention") == "in_progress_roots":
                assert root in {row["id"] for row in value["items"]}
            if name == "flow_list":
                assert waiting in {row["task_id"] for row in value["items"]}


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
