"""Check cleanup against the same moved and project-owned files on every public transport."""
import base64
from contextlib import ExitStack, closing
from functools import partial
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

from support.harness import connect

AGENT = {"kind": "agent", "agent": "Jade", "session": "release"}
MAX_REVISION = (1 << 63) - 1
FIRST_UNSAFE_INTEGER = (1 << 53) + 1


def summary(result):
    return [f"{key.replace('_', ' ').capitalize()}: {str(value).lower() if type(value) is bool else value}"
            for key, value in result.items()]


def cli_call(cli, project, tool, args, error):
    group, command = tool.split("_", 1)
    flags = [group, command.replace("_", "-")]
    for key, value in args.items():
        if key == "author":
            flags.extend(["--author", value["agent"], "--session", value["session"]])
            continue
        flag = "--" + key.replace("_", "-")
        if isinstance(value, list):
            for item in value:
                flags.extend([flag[:-1], json.dumps(item) if key == "items" else item])
        elif value is True:
            flags.append(flag)
        elif value is None:
            flags.append(flag + "=")
        else:
            flags.extend([flag, str(value)])
    run = subprocess.run([*cli, *flags, "--json"], cwd=project, capture_output=True, text=True, timeout=15)
    if error:
        assert run.returncode == 2 and not run.stdout and run.stderr.startswith(error + ": "), run
        assert len(run.stderr.splitlines()) >= 2, run
        return {"message": run.stderr}
    assert run.returncode == 0 and not run.stderr, run
    result = json.loads(run.stdout)
    if args.get("retired") and result["items"]:
        text = subprocess.check_output([*cli, *flags], cwd=project, text=True, timeout=15)
        assert text.splitlines() == [f"{row.get('task_id', '')}  {row['name']}  revision {row['revision']}"
                                     for row in result["items"]], text
    elif args.get("request_key") or args.get("dry_run"):
        # Replaying the exact command also checks the human renderer without a second publication.
        text = subprocess.check_output([*cli, *flags], cwd=project, text=True, timeout=15)
        assert sorted(text.splitlines()) == sorted(summary(result)), (tool, text, result)
    return result


def mcp_call(api, project, tool, args, error):
    reply = api.send("tools/call", {"name": tool, "arguments": {"project": str(project), **args}})
    result = reply["structuredContent"]
    text = reply["content"][0]["text"]
    if error:
        assert reply["isError"] and result["code"] == error and result["message"] and result["fix"], reply
    else:
        assert not reply.get("isError"), reply
        if tool == "artifact_list":
            assert json.loads(text) == result
        else:
            assert sorted(text.splitlines()) == sorted(summary(result)), reply
    return result


def camel(key):
    head, *tail = key.split("_")
    return head + "".join(part.capitalize() for part in tail)


def wire(tool, args):
    request = {camel(k): v for k, v in args.items()}
    if "items" in args:
        request["items"] = [{camel(k): str(v) if k == "if_revision" else v for k, v in item.items()}
                            for item in args["items"]]
    if "assignee" in args:
        request["assignee"] = {"value": args["assignee"]}
    if tool.endswith("_delete"):
        request.setdefault("dryRun", False)
    if tool == "artifact_delete":
        request.setdefault("keepCurrent", False)
    return request


def baboon(stack, origin, protocol, encoding):
    script = Path(__file__).parent / "support/cleanup.mjs"
    peer = stack.enter_context(subprocess.Popen(["node", script, origin, protocol, encoding],
                                               stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True))

    def send(tool, request, error):
        print(json.dumps({"method": camel(tool), "input": request}), file=peer.stdin, flush=True)
        reply = json.loads(peer.stdout.readline())
        if error:
            assert reply.get("status") == ({"conflict": 409, "invalid_argument": 400}[error]
                                           if protocol == "http" else None), reply
            failure = reply["error"]
            assert failure["code"] == error and failure["message"] and failure["fix"], (request, reply)
            return failure
        assert "result" in reply, (request, reply)
        result = reply["result"]
        if tool == "artifact_list":
            return {"project": result["project"], "items": [
                dict(task_id=row["taskId"], name=row["name"], revision=int(row["revision"]),
                     version_count=int(row["versionCount"])) for row in result["items"]]}
        for key in ("updated", "tasks", "versions", "artifacts"):
            if key in result:
                result[key] = int(result[key])
        if tool.endswith("_delete"):
            result["cleanup_pending"] = result.pop("cleanupPending")
            result["dry_run"] = result.pop("dryRun")
            if result["snapshot"] is None:
                del result["snapshot"]
        return result

    return send


def state(project):
    base = project / ".ori"
    with closing(sqlite3.connect((base / "ledger.db").as_uri() + "?mode=ro", uri=True)) as db:
        rows = tuple(db.iterdump())
    return rows, {path: path.read_bytes() for path in (base / "storage").rglob("*") if path.is_file()}


def seed(api, source, project):
    for path, key in [(source, "SRC"), (project, "DST")]:
        path.mkdir()
        api.call("project_add", path, key=key)
        # Exercise valid public revisions which round to a different value in a JS number.
        with closing(sqlite3.connect(path / ".ori/ledger.db")) as db, db:
            db.execute("UPDATE native_clock SET counter=?", (FIRST_UNSAFE_INTEGER - 1,))
        task = api.add_task(path, "Print proof", "", assignee="Lee")
        owner = {"task": task} if path == source else {}
        versions = []
        for version in ("one", "two", "three"):
            guard = {"if_revision": versions[-1]} if versions else {}
            data = base64.b64encode(f"{key}-{version}".encode()).decode()
            row = api.call("artifact_add", path, name="proof.txt", author=AGENT, bytes_base64=data, **owner, **guard)
            versions.append(row["revision"])
        if path == source:
            original = task
            source_versions = versions
            api.call("task_log", path, task=task, author=AGENT, text="Control print",
                     artifact="proof.txt", artifact_revision=versions[0])
    assert versions == source_versions and int(float(versions[-1])) != versions[-1], versions
    moved = api.call("task_move", source, task=original, author=AGENT, root=True, to_project=str(project))["id"]
    return task, moved, versions


def verify_raw(send, project, task, files, show):
    common = dict(project=str(project), author=AGENT, requestKey="invalid")
    one = {"task": task, "ifRevision": str(show(task)["revision"])}
    first, second = wire("artifact_delete", {"items": files})["items"]
    assert first["ifRevision"] == second["ifRevision"] and "task" not in first
    assert show(task)["assignee"] == "Lee"
    before = state(project)
    assert len(before[1]) == 6
    for tool, body in [
        ("task_update_bulk", dict(items=[one], assignee={"value": "Pat"})),
        ("task_delete", dict(items=[one], dryRun=False)),
        ("artifact_update", dict(items=[dict(first, newName="new.txt")])),
        ("artifact_delete", dict(items=[first], dryRun=False, keepCurrent=False)),
    ]:
        def unknown(field, **patch):
            failure = send(tool, {**common, **body, **patch}, "invalid_argument")
            assert failure["message"] == f"unknown field {camel(tool)}.{field}" and "camelCase" in failure["fix"], failure

        unknown("request_key", request_key="other")
        unknown("author.user", author=dict(AGENT, user="Pat"))
        item = body["items"][0]
        snake = dict(item, if_revision=item["ifRevision"])
        del snake["ifRevision"]
        unknown("items[0].if_revision", items=[snake])
        if tool.startswith("artifact_"):
            unknown("items[0].taskId", items=[dict(item, taskId=second["task"])])
            unknown("items[1].task_id", items=[item, dict(item, task_id=second["task"])])
        if tool == "artifact_update":
            unknown("items[0].new_name", items=[dict(first, new_name="new.txt")])
        if tool == "task_update_bulk":
            unknown("assignee.text", assignee={"text": "Pat"})
        for key in ("dry_run", "keep_current"):
            field = camel(key)
            if field not in body:
                continue
            missing = {**common, **body}
            del missing[field]
            assert field in send(tool, missing, "invalid_argument")["message"]
            typo = send(tool, {**missing, key: True}, "invalid_argument")
            assert f"{camel(tool)}.{key}" in typo["message"] and "camelCase" in typo["fix"]
            for value in (None, "true", 0):
                failure = send(tool, {**missing, field: value}, "invalid_argument")
                assert "boolean" in failure["message"], failure
        assert state(project) == before, tool

    for assignee, expected in [(None, "Lee"), ({}, None), ({"value": "Pat"}, "Pat"), ({"value": None}, None)]:
        one["ifRevision"] = str(show(task)["revision"])
        result = send("task_update_bulk", dict(project=str(project), author=AGENT, items=[one],
                                               assignee=assignee, addTags=["print"]), None)
        assert result == dict(project=str(project), updated=1) and show(task)["assignee"] == expected


def exercise(api, root, label, invoke, raw):
    project = root / label
    task, moved, versions = seed(api, root / (label + "-source"), project)
    files = [dict(name="proof.txt", if_revision=versions[-1], **owner) for owner in ({}, {"task": moved})]
    rename = [dict(item, new_name="final.txt") for item in files]

    def show(task):
        return api.call("task_show", project, task=task)

    def targets(*ids):
        return [dict(task=t, if_revision=show(t)["revision"]) for t in ids]

    def read(name, revision, expected, **owner):
        result = api.call("artifact_read", project, name=name, revision=revision,
                          error="not_found" if expected is None else None, **owner)
        if expected is not None:
            assert base64.b64decode(result["bytes_base64"]) == expected.encode(), result

    def call(tool, *, error=None, **args):
        if tool != "artifact_list":
            args["author"] = AGENT
        result = invoke(project, tool, args, error)
        if not error:
            assert result["project"] == str(project), result
        return result

    def apply(tool, items, key, counts=None, **fields):
        args = dict(items=items, request_key=key, **fields)
        if counts is None:
            expected = dict(project=str(project), updated=len(items))
        else:
            tasks, artifacts, versions = counts
            expected = dict(project=str(project), tasks=tasks, artifacts=artifacts, versions=versions,
                            dry_run=False, cleanup_pending=False)
            before = state(project)
            preview = call(tool, items=items, dry_run=True, **fields)
            token = preview["snapshot"]
            assert token and preview == dict(expected, dry_run=True, snapshot=token), preview
            if len(items) > 1:
                refusal = call(tool, items=items[::-1], snapshot=token, error="conflict", **fields)
                assert "snapshot" in refusal["message"], refusal
            assert state(project) == before
            args["snapshot"] = token
        generation = api.call("project_status", project)["generation"]
        result = call(tool, **args)
        assert result == expected, (tool, result, expected)
        assert api.call("project_status", project)["generation"] == generation + 1
        after = state(project)
        assert call(tool, **args) == expected
        changed = dict(args, items=[dict(items[0], if_revision=0)])
        refusal = call(tool, error="conflict", **changed)
        assert "request key" in refusal["message"], refusal
        assert state(project) == after, tool

    def listing(retired):
        rows = call("artifact_list", **({"retired": True} if retired else {}))["items"]
        return sorted((r.get("task_id") or "", r["name"], r["revision"], r["version_count"]) for r in rows)

    latest = versions[-1]
    assert listing(False) == [("", "proof.txt", latest, 3), (moved, "proof.txt", latest, 3)]
    assert listing(True) == []
    if raw:
        verify_raw(raw, project, task, files, show)
    selected = targets(task, moved)
    before = state(project)
    for tool, items, args in [
        ("task_update_bulk", selected, {"assignee": "Pat"}),
        ("task_delete", selected, {}),
        ("artifact_update", rename, {}),
        ("artifact_delete", files, {}),
    ]:
        call(tool, items=[], error="invalid_argument", **args)
        call(tool, items=[items[0]] * 2, error="invalid_argument", **args)
        for revision in (-1, 0, MAX_REVISION):
            stale = [items[0], dict(items[1], if_revision=revision)]
            call(tool, items=stale, error="invalid_argument" if revision < 0 else "conflict", **args)
        if not label.endswith("ueba"):
            call(tool, items=[dict(items[0], if_revision=MAX_REVISION + 1)], error="invalid_argument", **args)
    call("artifact_update", items=[rename[0], dict(rename[1], new_name="proof.txt")], error="conflict")
    call("artifact_delete", items=files, error="conflict")
    assert state(project) == before

    apply("task_update_bulk", selected[:1], "assign", assignee="Pat")
    assert show(task)["assignee"] == "Pat" and show(moved)["assignee"] == "Lee"
    for status, fields in [
        ("in-progress", dict(add_tags=["release"])),
        ("blocked", dict(assignee=None)),
        ("paused", dict(remove_tags=["release"])),
        ("closed", dict(disposition="rejected")),
        ("planned", dict(assignee="Sam")),
    ]:
        reason = f"Change to {status}"
        apply("task_update_bulk", targets(task, moved), status, status=status, reason=reason, **fields)
        for target in (task, moved):
            row = show(target)
            assert row["status"] == status
            if status == "in-progress":
                assert row["assignee"] == ("Pat" if target == task else "Lee") and "release" in row["tags"]
            else:
                assert row["assignee"] == ("Sam" if status == "planned" else None)
            if status == "paused":
                assert "release" not in row["tags"]
            if status == "closed":
                assert row["disposition"] == "rejected"
            update = api.call("task_history", project, task=target, limit=1)["events"][0]
            event = api.call("task_history", project, task=target, status=[status], limit=1)["events"][0]
            assert update["author"] == AGENT and event["description"] == reason, (update, event)

    apply("artifact_delete", files, "prune", (0, 2, 3), keep_current=True)
    read("proof.txt", versions[0], "SRC-one", task=moved)
    read("proof.txt", versions[0], None)
    for owner, content in (({}, "DST-three"), ({"task": moved}, "SRC-three")):
        read("proof.txt", versions[1], None, **owner)
        read("proof.txt", latest, content, **owner)
    apply("artifact_update", rename, "rename")
    assert listing(True) == [("", "proof.txt", latest, 1), (moved, "proof.txt", latest, 2)]
    (_, name, rev, count), (owner, other, moved_rev, moved_count) = listing(False)
    assert (name, count, owner, other, moved_count) == ("final.txt", 1, moved, "final.txt", 1)
    read("final.txt", moved_rev, "SRC-three", task=moved)
    apply("artifact_update", [dict(name=name, if_revision=rev, new_name="published.txt")], "publish")
    # Direct, unkeyed writes need no prior preview or UI approval.
    assert call("artifact_delete", items=files[:1]) == dict(project=str(project), tasks=0, artifacts=1,
                                                            versions=1, dry_run=False, cleanup_pending=False)
    read("proof.txt", latest, None)
    read("proof.txt", latest, "SRC-three", task=moved)
    temporary = api.add_task(project, "Temporary", "")
    assert call("task_delete", items=targets(temporary)) == dict(project=str(project), tasks=1, artifacts=0,
                                                                 versions=0, dry_run=False, cleanup_pending=False)
    child = api.add_task(project, "Check label", "", parent=moved, kind="sub_task")
    selected = targets(task, moved)
    call("task_delete", items=selected, error="conflict")
    apply("task_delete", selected, "branch", (3, 2, 3), recursive=True)
    for deleted in (child, moved, task, temporary):
        api.call("task_show", project, task=deleted, error="not_found")
    assert listing(True) == [("", "final.txt", rev, 1)]
    ((owner, name, revision, count),) = listing(False)
    assert (owner, name, count) == ("", "published.txt", 1)
    read(name, revision, "DST-three")
    print(f"{label} cleanup passed", flush=True)


def verify(binary, root):
    home = root / "registry"
    os.environ["ORI_HOME"] = str(home)
    with ExitStack() as stack:
        cli, api = connect(stack, binary, home)
        exercise(api, root, "mcp", partial(mcp_call, api), None)
        exercise(api, root, "cli", partial(cli_call, cli), None)
        for protocol in ("http", "ws"):
            for encoding in ("json", "ueba"):
                with ExitStack() as connection:
                    send = baboon(connection, api.url[:-4], protocol, encoding)

                    def invoke(project, tool, args, error):
                        return send(tool, wire(tool, {"project": str(project), **args}), error)

                    exercise(api, root, f"{protocol}-{encoding}", invoke, send if encoding == "json" else None)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-cleanup-") as directory:
        verify(str(Path(sys.argv[1]).resolve(strict=True)), Path(directory).resolve())
