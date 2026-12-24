#!/usr/bin/env python3
"""Exercise the timeline through the packaged CLI and MCP server."""
from contextlib import ExitStack
from base64 import b64encode
from hashlib import sha256
import json
import os
from pathlib import Path
import runpy
import sys
import tempfile

support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))


def check(binary):
    with tempfile.TemporaryDirectory() as directory, ExitStack() as stack:
        root = Path(directory).resolve()
        cli = support["start"](stack, binary, root / "home", os.environ)
        api = support["Mcp"](cli)
        project = root / "project"
        project.mkdir()
        api.call("project_add", project, key="TL")
        actor = {"kind": "agent", "agent": "Mira", "session": "42"}
        owner = {"kind": "owner"}

        def call(tool, **args):
            return api.call(tool, project, **args)

        def page(**args):
            return call("timeline", **args)

        task = call("task_add", type="task", title="Index", desc="Original", author=actor)["id"]
        call("task_update", task=task, status="paused", reason="Waiting", author=actor)
        initial = page()
        assert [r["type"] for r in initial["items"]] == ["status", "created"]
        change = initial["items"][0]
        assert change["previous_status"] == "planned" and change["new_status"] == "paused"
        for invalid in ([], None, ["paused"], ["started"], ["invalid"]):
            page(event=invalid, error="invalid_argument")
        page(kind="timeline", error="invalid_argument")
        call("project_activity", error="not_found")
        assert initial["items"][0]["reason"] == "Waiting"
        assert initial["items"][1]["desc"] == "Original"
        assert json.loads(support["invoke"](cli, project, "timeline", "--json")) == initial
        summary = support["invoke"](cli, project, "timeline", "--limit", "1")
        assert all(v in summary for v in ("Mira", "42", "Waiting", task, "--cursor"))
        assert "timeline" in support["invoke"](cli, project, "timeline", "--help")
        question = call("task_add", type="decision", parent=task, title="Which corpus?",
                        options=["July", "June"], author=actor)["id"]
        call("task_answer", task=question, author=owner, answer=1, reason="Complete")
        call("task_reopen", task=question, author=owner, reason="Review")
        call("task_update", task=question, author=actor, title="Revised")
        cursor = page(limit=1)["next_cursor"]
        continuation = support["invoke"](cli, project, "timeline", "--limit", "1", "--cursor", cursor)
        for text in (summary, continuation):
            token = text.split("--cursor ", 1)[1].split()[0]
            assert text.count(token) == 1, text.count(token)
        answer, = page(task=question, event=["task_answer"])["items"]
        assert (answer["question"], answer["answer"], answer["reason"]) == ("Which corpus?", "July", "Complete")
        assert answer["author"] == owner
        nested = page(task=task, descendants=True, limit=100)["items"]
        assert {r["task_id"] for r in nested} == {task, question}
        assert [r for r in nested if r["task_id"] == task] == page(task=task, limit=100)["items"]
        assert {r["task_title"] for r in nested if r["task_id"] == question} == {"Revised"}
        page(descendants=True, error="invalid_argument")
        note = "月" * 3000
        for _ in range(2):
            call("task_note", task=task, author=actor, text=note, request_key="once")
        row, = page(task=task, event=["note"])["items"]
        assert row["truncated"] and len(row["text"].encode()) <= 1024

        def detail(row, **owner_scope):
            text = []
            cursor = row["cursor"]
            while cursor:
                chunk = call("task_read", cursor=cursor, limit=301, **owner_scope)
                text.append(chunk["text"])
                cursor = chunk["next_cursor"]
                assert chunk["eof"] == (cursor is None) and "next_offset" not in chunk
            return json.loads("".join(text))

        assert detail(row, task=task)["text"] == note
        call("task_read", cursor=row["cursor"], task=question, error="cursor_stale")
        call("task_read", cursor=row["cursor"], error="cursor_stale")
        long_actor = {"kind":"agent", "agent":"A" * 1100, "session":"Ω" * 700}
        name = "path/" * 300 + "report.txt"
        blob = b"Private report"
        upload = dict(name=name, bytes_base64=b64encode(blob).decode(), author=long_actor, request_key="upload")
        stored = call("artifact_add", **upload)
        assert call("artifact_add", **upload) == stored
        artifact, = page(event=["artifact_add"])["items"]
        assert "task_id" not in artifact and artifact["truncated"] and artifact["task_title"] is None
        full = detail(artifact)
        assert full["artifact_change"]["name"] == name and full["author"] == long_actor
        call("task_read", cursor=artifact["cursor"], task=task, error="cursor_stale")
        call("artifact_remove", name=name, if_revision=stored["revision"], author=owner)
        assert detail(artifact) == full
        path = root / "document"
        path.write_bytes(blob)
        support["invoke"](cli, project, "artifact", "add", str(path), "--task", task,
                          "--author", "Mira", "--session", "42")
        publication, = page(event=["artifact_add"], task=task)["items"]
        assert publication["author"] == actor
        begin = call("artifact_upload_begin", task=task, name=path.name,
                     if_revision=publication["artifact_change"]["revision"])
        digest = sha256(blob).hexdigest()
        call("artifact_upload_chunk", upload=begin["upload"], offset=0,
             bytes_base64=b64encode(blob).decode(), sha256=digest)
        for _ in range(2):
            call("artifact_upload_finish", upload=begin["upload"], size=len(blob), sha256=digest, author=actor)
        replacement, = page(event=["artifact_replace"], task=task)["items"]
        assert replacement["author"] == actor
        assert replacement["artifact_change"]["previous_revision"] == publication["artifact_change"]["revision"]
        assert artifact["revision"] == stored["revision"], artifact
        assert publication["revision"] == publication["artifact_change"]["revision"], publication
        assert replacement["revision"] == replacement["artifact_change"]["revision"] != publication["revision"], replacement
        assert replacement["revision"] == call("artifact_show", task=task, name=path.name)["revision"], replacement
        call("flow_start", task=task, author=owner)
        started, = page(event=["flow_start"], task=task)["items"]
        assert started["revision"] == call("task_show", task=task)["revision"], started
        call("flow_pause", task=task, checkpoint="Waiting for evidence", next="Read report", author=actor)
        call("flow_resume", task=task, author=actor)
        call("flow_close", task=task, outcome="Accepted report", author=owner)
        pause, = page(event=["flow_pause"])["items"]
        assert pause["checkpoint"] == "Waiting for evidence" and pause["next"] == "Read report"
        call("task_archive", task=task, archive_disposition="cancelled", author=owner)
        call("task_reopen", task=task, reason="Continue", author=owner)
        branch = page(task=question, event=["branch_archive", "branch_reopen"])["items"]
        assert [r["type"] for r in branch] == ["branch_reopen","branch_archive"]
        assert page(task=task,event=["flow_retired"])["items"][0]["author"] == owner

        for size in (1, 2, 100):
            expected = page(limit=100)["items"]
            args = {"limit":size}
            actual = []
            while True:
                batch = page(**args)
                actual.extend(batch["items"])
                if not batch["next_cursor"]:
                    break
                args["cursor"] = batch["next_cursor"]
                call("task_note", task=task, author=actor, text="Concurrent")
            assert actual == expected
        cursor = page(limit=1)["next_cursor"]
        page(cursor=cursor, event=["log"], error="cursor_stale")
        before_logs = call("project_status")["recent"]
        call("task_log", task=task, author=actor, text="Operational message")
        assert call("project_status")["recent"] == before_logs
        assert all(item["type"] != "log" for item in page(limit=100)["items"])
        logs = page(event=["log"])
        assert [item["text"] for item in logs["items"]] == ["Operational message"]
        mixed_page = page(event=["log", "status"], limit=1)
        assert mixed_page["items"] == logs["items"]
        assert page(event=["status", "log", "status"], cursor=mixed_page["next_cursor"])["items"] == page(event=["status"])["items"]
        assert json.loads(support["invoke"](cli, project, "timeline", "--event", "status", "--event", "log", "--json")) == page(event=["status", "log"])
        page(cursor=row["cursor"], error="cursor_stale")
        call("task_read", task=task, cursor=cursor, error="cursor_invalid")
        page(since="wrong", error="invalid_argument")
        page(since="2026-01-01T00:00:00Z", until="2026-01-01T00:00:00Z", error="invalid_argument")
        stamp = row["recorded_at"]
        assert row in page(since=stamp, event=["note"], limit=100)["items"]
        assert row not in page(until=stamp, event=["note"], limit=100)["items"]
        probe = call("task_add", type="task", title="Index", author=actor)["id"]
        before = page(task=probe)
        call("task_update", author={"kind":"owner"}, task=probe, title="Index")
        call("task_update", author={"kind":"owner"}, task=probe, status="planned")
        no_op = page(task=probe) == before
        call("task_update", author={"kind":"owner"}, task=probe, title="Index", desc="Actual fix")
        mixed = page(task=probe)["items"][0]["patch"]
        call("task_update", author={"kind":"owner"}, task=probe, status="paused", reason="月"*1200)
        paused = page(task=probe)["items"][0]
        expanded = detail(paused, task=probe)
        created = page(task=question, event=["created"])["items"][0]
        rendered = support["invoke"](cli, project, "timeline", "--task", question, "--event", "created")
        missing = [v for v in (task, created["event_id"], "decision") if v not in rendered]
        proof = call("artifact_link", author={"kind":"owner"}, task=probe, name="proof/report.txt", location="https://example.test/proof")
        call("task_log", task=probe, text="Reviewed", author=actor, artifact="proof/report.txt",
             artifact_revision=proof["revision"], working_revision="abc123")
        logs = support["invoke"](cli, project, "timeline", "--task", probe, "--event", "log")
        missing += [v for v in ("proof/report.txt", str(proof["revision"]), "abc123") if v not in logs]
        linked = support["invoke"](cli, project, "timeline", "--task", probe, "--event", "artifact_link")
        observed = expanded["type"], missing, "artifact_link" in linked, no_op, mixed
        assert observed == ("status", [], False, True, {"desc": "Actual fix"}), observed
        assert paused["truncated"] and paused["task_title"] == "Index"
        call("task_update", author={"kind":"owner"}, task=probe, title="Updated name", status="in-progress", reason="Second review")
        assert detail(paused, task=probe) == expanded
        assert {r["task_title"] for r in page(task=probe, limit=100)["items"]} == {"Updated name"}
        args = {"project": str(project), "task": probe, "event": ["status"], "limit": 1}
        reply = api.send("tools/call", {"name": "timeline", "arguments": args})
        assert reply["structuredContent"]["items"][0]["patch"] == {"status":"in-progress","title":"Updated name"}
        command = support["invoke"](cli, project, "timeline", "--task", probe, "--event", "status", "--limit", "1")
        for output in (command, reply["content"][0]["text"]):
            assert "Title  Updated name" in output and output.count("Second review") == 1, output
            assert output.count("in-progress") == 1 and '"title":' not in output, output
        options = [str(i) + "漢" * 450 for i in range(18)]
        call("task_update", task=question, title="A" * 1200, options=options, author=actor)
        edited = page(task=question, limit=1)["items"][0]
        assert edited["patch"]["title"] == "A" * 1024 and edited["task_title"] == "A" * 512
        assert edited["patch"]["options"] == [s.encode()[:1024].decode(errors="ignore") for s in options[:16]]
        assert detail(edited, task=question)["patch"] == {"title":"A" * 1200, "options":options}
        call("task_log", task=task, author=owner, text="Owner checkpoint")
        call("task_note", task=task, author=owner, text=note)
        tools = {t["name"]: t for t in api.send("tools/list", {})["tools"]}
        events = tools["timeline"]["inputSchema"]["properties"]["event"]["items"]["enum"]
        history = page(event=events, limit=100)
        assert history["next_cursor"] is None
        kept = {"created", "status", "task_answer", "task_reopen", "archive", "reopen",
                "move", "flow_close", "flow_await"}
        selected = [r for r in history["items"] if r["type"] != "import"
                    and (r["author"] == owner or r["type"] in kept)]
        for filters in ([], ["status", "log", "note", "updated"]):
            expected = [r for r in selected if not filters or r["type"] in filters]
            flags = [arg for kind in filters for arg in ("--event", kind)]
            query = {"limit": 3}
            if filters:
                query["event"] = filters
            actual = []
            while True:
                batch = call("recap", **query)
                cursor = ["--cursor", query["cursor"]] if "cursor" in query else []
                command = support["invoke"](cli, project, "recap", "--json", "--limit", "3", *flags, *cursor)
                assert json.loads(command) == batch
                actual.extend(batch["items"])
                if batch["next_cursor"] is None:
                    break
                assert batch["items"] and len(actual) < len(expected)
                query["cursor"] = batch["next_cursor"]
            assert actual == expected
        assert [r["text"] for r in selected if r["type"] == "log"] == ["Owner checkpoint"]
        pinned, = call("recap", event=["note"])["items"]
        assert pinned["truncated"] and detail(pinned, task=task)["text"] == note
        reply = api.send("tools/call", {"name": "recap", "arguments": {
            "project": str(project), "task": task, "descendants": True, "event": ["task_answer"]}})
        assert reply["structuredContent"]["items"] == page(task=question, event=["task_answer"])["items"]
        human = support["invoke"](cli, project, "recap", "--task", task, "--descendants", "--event", "task_answer")
        for text in (human, reply["content"][0]["text"]):
            assert all(word in text for word in ("Owner", "answered", question, "July", "Complete")), text

        imported = root / "imported"
        imported.mkdir()
        api.call("project_add", imported, key="IMP")
        snapshot = runpy.run_path(str(Path(__file__).parent / "support/static_snapshot.py"))
        source = snapshot["write"](root / "snapshot", [snapshot["entry"]("a", "Imported", author=owner)])
        support["invoke"](cli, imported, "project", "import", source)
        assert api.call("timeline", imported, event=["import"])["items"]
        empty = json.loads(support["invoke"](cli, imported, "recap", "--event", "import", "--json"))
        assert empty == {"items": [], "next_cursor": None, "unavailable": []}
        print("Timeline capture, stable pages, filters, attribution and pinned details passed.")


if __name__ == "__main__":
    check(sys.argv[1])
