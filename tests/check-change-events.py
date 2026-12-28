"""Verify generation notifications through long-lived SSE and real MCP operations."""
from contextlib import ExitStack
from concurrent.futures import ThreadPoolExecutor
import base64
import hashlib
import json
import os
from pathlib import Path
import sys
import tempfile
import time
from urllib.parse import urlencode
from urllib.request import urlopen

from support.daemon import start_daemon as start
from support.harness import Mcp, invoke


def event(stream):
    kind = None
    while line := stream.readline():
        line = line.decode().rstrip("\r\n")
        if line.startswith("event:"):
            kind = line.partition(":")[2].strip()
        if line.startswith("data:"):
            return kind, json.loads(line.partition(":")[2])
    raise EOFError("stream closed")


def verify(binary, root):
    daemon = ExitStack()
    with daemon, ExitStack() as streams, ThreadPoolExecutor(1) as pool:
        cli = start(daemon, str(binary), root / "registry", os.environ)
        api = Mcp(cli)
        url = "http://127.0.0.1:" + cli[2] + "/admin/api/events"
        workspace = streams.enter_context(urlopen(url, timeout=4))
        assert event(workspace) == ("snapshot", {"projects":[]})
        project = root / "project"
        project.mkdir()
        invoke(cli, project, "project", "add")
        generation = api.call("project_status", project)["generation"]
        registered = {"project":str(project), "generation":generation}
        assert event(workspace) == ("change", registered)
        scoped = streams.enter_context(urlopen(url + "?" + urlencode({"project":str(project)}), timeout=4))
        assert event(scoped) == ("snapshot", {"projects":[registered]})
        (project / "sub").mkdir()
        inside = streams.enter_context(urlopen(url + "?" + urlencode({"project":str(project / "sub")}), timeout=4))
        assert event(inside) == ("snapshot", {"projects":[registered]})
        call = dict(type="task", title="Release", author={"kind":"owner"}, request_key="release-once")
        pending = pool.submit(event, scoped)
        added = api.call("task_add", project, **call)
        change = pending.result(timeout=1)
        assert change == ("change", {"project":str(project),"generation":generation+1}), change
        assert api.call("task_show", project, task=added["id"])["title"] == "Release"
        assert event(workspace) == change
        same = api.call("task_add", project, **call)
        assert same == added
        api.call("task_update", project, author={"kind":"owner"}, task=added["id"], if_revision=0, title="Wrong", error="conflict")
        api.call("task_update", project, author={"kind":"owner"}, task=added["id"], title="Correct")
        assert event(scoped) == ("change", {"project":str(project),"generation":generation+2})
        reconnect = streams.enter_context(urlopen(url, timeout=4))
        assert event(reconnect) == ("snapshot", {"projects":[{"project":str(project),"generation":generation+2}]})
        # Staging is visible through upload status, but does not change a project generation.
        raw = b"report"
        digest = hashlib.sha256(raw).hexdigest()
        stage = api.call("artifact_upload_begin", project, task=added["id"], name="result", filename="report.txt")
        api.call("artifact_upload_chunk", project, upload=stage["upload"], offset=0,
                 bytes_base64=base64.b64encode(raw).decode(), sha256=digest)
        assert api.call("project_status", project)["generation"] == generation + 2
        finish = dict(upload=stage["upload"], size=len(raw), sha256=digest, request_key="finish-once")
        stored = api.call("artifact_upload_finish", project, author={"kind":"owner"}, **finish)
        assert event(scoped) == ("change", {"project":str(project),"generation":generation+3})
        finish_reply = api.call("artifact_upload_finish", project, author={"kind":"owner"}, **finish)
        assert finish_reply == stored
        api.call("flow_start", project, author={"kind":"owner"}, task=added["id"])
        assert event(scoped) == ("change", {"project":str(project),"generation":generation+4})
        for offset in (2, 3, 4):
            assert event(workspace) == ("change", {"project": str(project), "generation": generation + offset})
        destination = root / "destination"
        destination.mkdir()
        invoke(cli, destination, "project", "add")
        _, registered = event(workspace)
        assert registered["project"] == str(destination)
        args = dict(task=added["id"], to_project=str(destination), request_key="move-once")
        moved = api.call("task_move", project, author={"kind":"owner"}, **args)
        moved_events = event(workspace), event(workspace)
        assert all(kind == "change" for kind, row in moved_events), moved_events
        changes = dict((row["project"],row["generation"]) for _,row in moved_events)
        assert changes == {str(project):generation+5,str(destination):registered["generation"]+1}
        assert api.call("task_show", destination, task=moved["id"])["title"] == "Correct"
        move_reply = api.call("task_move", project, author={"kind":"owner"}, **args)
        assert move_reply == moved
        started = time.monotonic()
        daemon.close()
        assert time.monotonic() - started < 2


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(sys.argv[1]).resolve(strict=True), Path(tmp).resolve())
