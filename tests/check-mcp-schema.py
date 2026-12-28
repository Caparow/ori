"""Exercise advertised result schemas against replies from the running server."""
from contextlib import ExitStack
import os
from pathlib import Path
from support.fixture import seed
import sys
import tempfile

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
