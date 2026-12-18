"""Exercise advertised result schemas against replies from the running server."""
from contextlib import ExitStack
import os
from pathlib import Path
import runpy
import sys
import tempfile

tests = Path(__file__).resolve().parent
fixture = runpy.run_path(str(tests / "support/fixture.py"))
support = fixture["support"]
assert_conforms = runpy.run_path(str(tests / "support/schema.py"))["assert_conforms"]


def verify(binary, directory):
    with ExitStack() as stack:
        cli = support["start"](stack, str(binary), directory / "registry", os.environ)
        rows = fixture["seed"](cli, directory)
        mcp = support["Mcp"](cli)
        tools = {tool["name"]: tool for tool in mcp.send("tools/list", {})["tools"]}
        for name, args in [
            ("recap", {"task": rows["root"], "descendants": True, "limit": 2}),
            ("task_list", {"parent": rows["phase"]}),
            ("task_list", {"parent": rows["phase"], "exclude_decisions": True}),
            ("task_decisions", {"task": rows["root"]}),
            ("task_history", {"task": rows["root"], "limit": 2}),
            ("artifact_list", {"task": rows["root"]}),
        ]:
            reply = mcp.send("tools/call", {"name": name, "arguments": {"project": rows["project"], **args}})
            assert_conforms(tools[name], reply)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
