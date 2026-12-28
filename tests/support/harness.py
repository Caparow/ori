import json
import os
from support.daemon import start_daemon
import subprocess
from urllib.request import Request, urlopen


def mcp_content(reply):
    value = reply.get("structuredContent")
    return value if value is not None else json.loads(reply["content"][0]["text"])


class Mcp:
    def __init__(self, cli):
        self.url = "http://127.0.0.1:" + cli[2] + "/mcp"
        self.headers = {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"}
        result = self.send("initialize", {"protocolVersion": "2025-11-25", "capabilities": {},
                                          "clientInfo": {"name": "ori-contract-test", "version": "1"}})
        self.headers["Mcp-Protocol-Version"] = result["protocolVersion"]
        self.send("notifications/initialized", {})

    def send(self, method, params):
        request = {"jsonrpc": "2.0", "method": method, "params": params}
        if method != "notifications/initialized":
            request["id"] = 1
        with urlopen(Request(self.url, data=json.dumps(request).encode(), headers=self.headers), timeout=15) as res:
            if session := res.headers.get("Mcp-Session-Id"):
                self.headers["Mcp-Session-Id"] = session
            data = res.read()
            if data:
                reply = json.loads(data)
                assert "result" in reply, reply
                return reply["result"]

    def add_task(self, project, title, desc, *, kind="task", parent=None, **attrs):
        if parent is not None:
            attrs["parent"] = parent
        return self.call("task_add", project, type=kind, title=title, desc=desc,
                         author={"kind":"agent","agent":"fixture","session":"setup"}, **attrs)["id"]

    def call(self, tool, project, *, error=None, **args):
        reply = self.send("tools/call", {"name": tool, "arguments": {"project": str(project), **args}})
        value = mcp_content(reply)
        if error is None:
            assert not reply.get("isError"), (tool, value)
        else:
            assert reply.get("isError") and value["code"] == error, (tool, value)
        return value


def invoke(cli, project, *args):
    result = subprocess.run([*cli, *args], cwd=project, text=True, capture_output=True, timeout=15)
    assert result.returncode == 0, (args, result.stderr, result.stdout)
    return result.stdout


def connect(stack, binary, home):
    cli = start_daemon(stack, binary, home, os.environ)
    return cli, Mcp(cli)


def ids_after_move(result, source, destination):
    assert result["project"] == str(destination)
    rows = result["mapping"]
    assert all(row["source_project"] == str(source) and row["destination_project"] == str(destination)
               for row in rows), rows
    ids = {row["source_id"]: row["destination_id"] for row in rows}
    assert len(rows) == len(ids) == len(set(ids.values())), rows
    return ids
