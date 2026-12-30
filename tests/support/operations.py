"""Round trips for public tasks, search and flow operations."""
import base64
from hashlib import sha256
import json
from support.paging import Chunks
from support.search import until

OWNER = {"kind": "owner"}
AGENT = {"kind": "agent", "agent": "release-reviewer", "session": "winter-build"}


def verify(call, invalid, cli, root):
    from support.harness import invoke

    alpha, beta = (root / name for name in ("matrix-alpha", "matrix-beta"))
    for project in (alpha, beta):
        project.mkdir()
        call("project_add", project=str(project), key="MAP")
    assert {str(alpha), str(beta)} <= set(call("project_list")["projects"])

    def on(tool, **args):
        return call(tool, project=str(alpha), **args)

    def reject(tool, **args):
        return invalid(tool, "invalid_argument", project=str(alpha), **args)

    def show(task):
        return on("task_show", task=task)

    def latest(task, kind):
        return next(e for e in on("task_history", task=task)["events"] if e["type"] == kind)

    def guarded(tool, *, project=alpha, **args):
        invalid(tool, "conflict", project=str(project), **dict(args, if_revision=args["if_revision"] + 1))
        return call(tool, project=str(project), **args)

    task = on("task_add", type="task", title="Matrix root", author=AGENT, status="blocked")["id"]
    other = on("task_add", type="task", title="Matrix bystander", author=OWNER, status="blocked")["id"]
    child = on("task_add", type="sub_task", title="Matrix leaf", parent=task, author=OWNER, status="blocked")["id"]
    detail = show(task)
    assert detail["title"] == "Matrix root" and detail["status"] == "blocked" and detail["desc"] == ""
    assert detail["author"] == latest(task, "created")["author"] == AGENT
    assert show(other)["author"] == OWNER
    closed = on("task_add", type="task", title="Matrix complete", author=OWNER, status="closed", disposition="completed")["id"]
    assert show(closed)["disposition"] == "completed"
    reject("task_add", type="task", title="Wrong author", author="release-reviewer")
    reject("task_add", type="task", title="Old state", author=OWNER, state="done")
    assert [r["id"] for r in on("task_list", task=child)["items"]] == [child]

    guarded("task_update", task=task, status="paused", reason="Evidence delayed", author=AGENT,
                      if_revision=detail["revision"])
    assert show(task)["status"] == "paused" and show(other)["status"] == "blocked"
    update = latest(task, "updated")
    assert (update["author"], update["previous_status"], update["new_status"], update["description"]) == (
        AGENT, "blocked", "paused", "Evidence delayed")
    guarded("task_update", author=OWNER, task=child, status="closed", disposition="rejected", if_revision=show(child)["revision"])
    assert show(child)["disposition"] == "rejected"
    on("task_update", author=OWNER, task=child, status="blocked", reason="Restored")
    reject("task_update", author=OWNER, task=task, state="done")

    history = on("task_history", task=task, status=["paused", "blocked"], limit=1)
    assert history["next_cursor"] and [e["new_status"] for e in history["events"]] == ["paused"]
    assert history["events"][0]["description"] == "Evidence delayed"
    second = on("task_history", task=task, status=["paused", "blocked"], limit=1, cursor=history["next_cursor"])
    assert [e["new_status"] for e in second["events"]] == ["blocked"]
    assert on("task_history", task=task, status=["closed"])["events"] == []
    assert latest(task, "updated")["new_status"] == "paused"
    reject("task_history", task=task, statuses=True)

    def ids(response):
        return {row["id"] for row in response["items"]}

    assert ids(on("task_list", root=True, status="blocked", text="Matrix")) == {other}
    blocked = ids(on("task_list", root=False, status="blocked", text="Matrix"))
    assert blocked == {other, child}, blocked
    assert ids(on("task_list", root=True, status="paused", text="Matrix")) == {task}
    visible = json.loads(invoke(cli, alpha, "task", "list", "--root", "--status", "paused", "--json"))
    assert ids(visible) == {task}
    remote = call("task_add", project=str(beta), type="task", title="Matrix remote", author=OWNER, status="blocked")["id"]
    assert remote == task
    filters = dict(all=True, root=True, status="blocked", text="Matrix", limit=1)
    page = call("task_list", **filters)
    assert len(page["items"]) == 1 and page["next_cursor"]
    rest = call("task_list", **filters, cursor=page["next_cursor"])
    assert len(rest["items"]) == 1 and rest["next_cursor"] is None
    assert {(r["project"], r["id"]) for r in page["items"] + rest["items"]} == {(str(alpha), other), (str(beta), remote)}
    invalid("task_list", "cursor_stale", **dict(filters, status="paused"), cursor=page["next_cursor"])

    decision_args = dict(type="decision", parent=task, options=["Same", "Same"], author=OWNER)
    question = on("task_add", title="Matrix choice", **decision_args)["id"]
    unanswered = on("task_add", title="Matrix undecided", **decision_args)["id"]
    guarded("task_answer", task=question, answer=2, reason="Second equally named option", author=AGENT,
            if_revision=show(question)["revision"])
    answered = show(question)
    assert (answered["answer"], answered["chosen_option"], answered["answerer"], answered["reason"]) == (
        "Same", 2, AGENT, "Second equally named option")
    event = latest(question, "task_answer")
    assert event["author"] == AGENT and event["reason"] == "Second equally named option"
    assert show(unanswered)["resolution"] == "open"
    assert ids(on("task_decisions", task=task, state="answered", direct=True)) == {question}
    assert ids(on("task_decisions", task=task, state="open", direct=True)) == {unanswered}
    assert ids(on("task_decisions", task=other, state="any")) == set()
    for state, expected in (("answered", question), ("open", unanswered)):
        response = call("task_decisions", all=True, state=state, text="Matrix")
        assert ids(response) == {expected}
        assert [row["project"] for row in response["items"]] == [str(alpha)]
    guarded("task_reopen", task=question, reason="Review the recorded choice", author=AGENT, if_revision=answered["revision"])
    assert show(question)["resolution"] == "open" and show(question)["answer"] is None
    assert latest(question, "task_reopen")["reason"] == "Review the recorded choice"
    invoke(cli, alpha, "task", "answer", question, "--answer", "2", "--author", AGENT["agent"],
           "--session", AGENT["session"], "--json")
    assert show(question)["answer"] == "2" and show(question)["chosen_option"] is None and show(question)["reason"] is None

    reject("task_archive", author=OWNER, task=other, title="Invented archive title", archive_disposition="cancelled")
    reject("task_archive", author=OWNER, task=other, archive_disposition="invalid-disposition")
    guarded("task_archive", task=other, reason="Duplicate work", author=AGENT, archive_disposition="superseded",
            if_revision=show(other)["revision"])
    archived = show(other)
    assert archived["title"] == "Matrix bystander" and archived["archived"] and archived["disposition"] == "superseded"
    event = latest(other, "archive")
    assert event["reason"] == "Duplicate work" and event["author"] == AGENT
    assert not show(task)["archived"]
    guarded("task_reopen", task=other, reason="New evidence", author=AGENT, next="Review evidence", if_revision=archived["revision"])
    reopened = show(other)
    assert not reopened["archived"] and reopened["status"] == "blocked" and reopened["next"] == "Review evidence"
    event = latest(other, "reopen")
    assert event["reason"] == "New evidence" and event["author"] == AGENT

    def edges(task):
        return {(r["edge"]["source"], r["edge"]["relation"], r["edge"]["target"]) for r in on("task_links", task=task)["items"]}

    invoke(cli, alpha, "task", "link", task, "--blocks", other, child)
    on("task_link", author=OWNER, task=task, relation="duplicate", targets=[other, child])
    assert edges(other) == {(task, "block", other), (task, "duplicate", other)}
    assert edges(child) == {(task, "block", child), (task, "duplicate", child)}
    on("task_unlink", author=OWNER, task=task, relation="block", targets=[other, child])
    assert edges(task) == {(task, "duplicate", other), (task, "duplicate", child)}
    assert edges(other) == {(task, "duplicate", other)} and edges(child) == {(task, "duplicate", child)}

    guarded("task_note", task=task, text="Matrix note", author=AGENT, if_revision=show(task)["revision"])
    assert show(task)["notes"][-1] == {"text": "Matrix note", "author": AGENT} and not show(other)["notes"]
    text = "a界bc" + "字" * 5000
    guarded("task_log", task=task, text=text, author=AGENT, if_revision=show(task)["revision"])
    on("task_log", task=other, text="Separate owner", author=OWNER)
    event = latest(task, "log")
    assert event["author"] == AGENT and event["text"].startswith("a界bc")
    log_event, = on("timeline", task=task, event=["log"])["items"]
    assert log_event["task_id"] == task and isinstance(log_event["event_id"], str) and log_event["text"].startswith("a界bc")
    assert on("timeline", task=other, event=["log"])["items"][0]["event_id"] != log_event["event_id"]
    cursor = log_event["cursor"]
    raw = ""
    next_cursor = cursor
    progress = Chunks()
    while next_cursor:
        part = on("task_read", task=task, cursor=next_cursor, limit=4000)
        progress.accept(next_cursor, part)
        raw += part["text"]
        next_cursor = part["next_cursor"]
    assert json.loads(raw)["text"] == text and json.loads(raw)["event_id"] == log_event["event_id"]
    invalid("task_read", "cursor_stale", project=str(alpha), task=other, cursor=cursor)
    continuation = next(c for c in event["continuations"] if c["field"] == "/text")
    restored = event["text"]
    cursor = continuation["cursor"]
    progress = Chunks(continuation)
    while cursor:
        part = on("task_read", task=task, cursor=cursor, limit=5000)
        progress.accept(cursor, part)
        restored += part["text"]
        cursor = part["next_cursor"]
    assert restored == text
    invalid("task_read", "cursor_stale", project=str(alpha), task=other, cursor=continuation["cursor"])

    flows(on, invalid, guarded, alpha, task, other)
    artifacts(on, guarded, invalid, alpha, task, other)
    search(call, on, invalid, alpha, beta, task, other, remote)

    branch = on("task_add", type="task", title="Transfer branch", author=OWNER)["id"]
    moved = guarded("task_move", author=OWNER, task=branch, to_project=str(beta), root=True, if_revision=show(branch)["revision"])
    assert call("task_show", project=str(beta), task=moved["id"])["title"] == "Transfer branch"
    invalid("task_show", "not_found", project=str(alpha), task=branch)
    cleanup(on, cli, alpha)
    compound_passes(on, invalid, cli, alpha)


def compound_passes(on, invalid, cli, project):
    from support.harness import invoke

    task = on("task_add", type="task", title="Release review", author=OWNER, next="Inspect")["id"]
    source = on("task_add", type="task", title="Open dependency", author=OWNER)["id"]
    on("task_link", task=source, relation="block", targets=[task], author=OWNER)
    problem = on("task_add", type="defect", title="External finding", affected=task, blocking=True, author=OWNER)
    questions = [on("task_add", type="decision", title=title, parent=task, author=OWNER)
                 for title in ("Which release?", "Where to publish?", "When to publish?", "Notify whom?")]
    initial = on("task_context", task=task)
    assert json.loads(invoke(cli, project, "task", "context", task, "--json")) == initial
    assert initial["flow"]["state"] == "absent" and initial["flow"]["budget_revision"] == 0
    assert initial["blockers"][0]["link"]["peer"]["id"] == source
    assert [row["id"] for row in initial["findings"]] == [problem["id"]]
    human = invoke(cli, project, "task", "context", task)
    assert initial["history_cursor"] in human and initial["next_cursor"] in human
    assert questions[0]["title"] in human and questions[-1]["title"] not in human
    tail = invoke(cli, project, "task", "context", task, "--cursor", initial["next_cursor"])
    assert questions[-1]["title"] in tail and questions[0]["title"] not in tail
    assert on("task_history", task=task, cursor=initial["history_cursor"]) == on("task_history", task=task)

    def guarded(operation, before, **fields):
        guards = dict(if_task_revision=before["task"]["revision"], if_flow_revision=before["flow"]["revision"],
                      if_budget_revision=before["flow"]["budget_revision"])
        args = dict(task=task, author=AGENT, **fields, **guards)
        for key, value in guards.items():
            invalid(operation, "conflict", project=str(project), **{**args, key: value + 1})
            assert on("task_context", task=task) == before
        return args

    start = guarded("flow_start_pass", initial, used=0, cap=2, key="draft", assignment="Prepare", request_key="draft-pass")
    invalid("flow_start_pass", "deadline_reached", project=str(project), deadline="2000-02-29T00:00:00Z", **start)
    assert on("task_context", task=task) == initial
    started = on("flow_start_pass", **start)
    assert started["flow"] == on("flow_status", task=task)
    assert started["receipt"]["used"] == 1
    invalid("task_context", "cursor_stale", project=str(project), task=task, cursor=initial["next_cursor"])
    invalid("task_history", "cursor_stale", project=str(project), task=task, cursor=initial["history_cursor"])
    current = on("task_context", task=task)
    advance = guarded("flow_pass_advance", current, key="draft", outcome="Ready", next_key="verify",
                      assignment="Review", next=None, note="Draft prepared", request_key="verify-pass")
    advanced = json.loads(invoke(cli, project, "flow", "pass", "advance", task, "--key", "draft", "--outcome", "Ready",
                                "--next-key", "verify", "--assignment", "Review", "--next=", "--note", "Draft prepared",
                                "--request-key", "verify-pass", "--author", AGENT["agent"], "--session", AGENT["session"],
                                "--if-flow-revision", str(advance["if_flow_revision"]),
                                "--if-task-revision", str(advance["if_task_revision"]),
                                "--if-budget-revision", str(advance["if_budget_revision"]), "--json"))
    assert advanced["flow"] == on("flow_status", task=task)
    after = on("task_context", task=task)
    assert after["task"].get("next") is None and after["task"]["revision"] == advanced["receipt"]["task_revision"]
    assert after["flow"]["budget"]["used"] == 2 and [row["key"] for row in after["open_passes"]] == ["verify"]
    assert on("flow_start_pass", **start) == started
    assert on("flow_pass_advance", **advance) == advanced
    invalid("flow_pass_advance", "budget_exhausted", project=str(project), task=task, author=AGENT,
            key="verify", outcome="Verified", next_key="extra", assignment="Excess", next="Must roll back")
    assert on("task_context", task=task) == after
    on("flow_pass_finish", task=task, author=AGENT, key="verify", outcome="Verified")


def cleanup(on, cli, project):
    from support.harness import invoke

    tasks = [on("task_add", type="task", title=title, author=OWNER)["id"] for title in ("Draft", "Notes")]
    def targets():
        return [dict(task=task, if_revision=on("task_show", task=task)["revision"]) for task in tasks]

    def items(rows):
        return [part for row in rows for part in ("--item", json.dumps(row))]

    def run(*args):
        return json.loads(invoke(cli, project, *args, "--json"))

    assert on("task_update_bulk", items=targets(), assignee="Pat", author=AGENT)["updated"] == 2
    assert run("task", "update-bulk", *items(targets()), "--assignee=", "--add-tag", "done",
               "--status", "blocked", "--reason", "Waiting")["updated"] == 2
    for task in tasks:
        row = on("task_show", task=task)
        assert row["assignee"] is None and row["tags"] == ["done"] and row["status"] == "blocked"
        assert on("task_history", task=task)["events"][0]["description"] == "Waiting"
    files = []
    for owner in ({}, {"task": tasks[0]}):
        source = dict(name="notes.txt", **owner)
        first = on("artifact_add", **source, bytes_base64="YQ==", author=OWNER)
        latest = on("artifact_add", **source, bytes_base64="Yg==", if_revision=first["revision"], author=OWNER)
        files.append(dict(**source, if_revision=latest["revision"]))
    assert run("artifact", "delete", *items(files), "--keep-current")["versions"] == 2
    rename = [dict(**file, new_name="draft.txt") for file in files]
    assert on("artifact_update", items=rename, author=AGENT)["updated"] == 2
    retired = run("artifact", "list", "--retired")
    assert any(item["name"] == "notes.txt" for item in retired["items"])
    preview = run("artifact", "delete", *items(files), "--dry-run")
    assert preview["dry_run"] and preview["artifacts"] == 2
    result = on("artifact_delete", items=files, snapshot=preview["snapshot"], author=OWNER)
    assert result["versions"] == 2 and not result["dry_run"]
    selected = targets()
    preview = on("task_delete", items=selected, author=OWNER, dry_run=True)
    assert preview["tasks"] == 2 and preview["artifacts"] == 1
    assert run("task", "delete", *items(selected), "--snapshot", preview["snapshot"])["tasks"] == 2


def flows(on, invalid, guarded, project, task, other):
    def status(owner):
        return on("flow_status", task=owner)

    def change(tool, **args):
        before = status(task)
        return guarded(tool, task=task, if_revision=before["revision"], **args)

    assert status(task)["state"] == status(other)["state"] == "absent"
    started = change("flow_start", author=OWNER)
    assert started["state"] == "running"
    assert status(task)["state"] == "running" and status(other)["state"] == "absent"
    assert [r["id"] for r in on("task_list", flow_state="running")["items"]] == [task]
    assert on("task_list", flow_state="waiting")["items"] == []
    paused = change("flow_pause", author=OWNER, checkpoint="pause point", next="read evidence")
    assert paused["state"] == "paused"
    assert status(task)["checkpoint"] == "pause point" and status(task)["next"] == "read evidence"
    change("flow_resume", author=OWNER)
    waiting = change("flow_await", author=OWNER, reason="Matrix approval", wait_key="matrix-approval")
    assert waiting["state"] == "waiting"
    assert status(task)["wait"] == {"reason": "Matrix approval", "key": "matrix-approval"}
    invalid("flow_resume", "conflict", author=OWNER, project=str(project), task=task, wait_key="unrelated", answer="Ignore this")
    resumed = change("flow_resume", author=OWNER, answer="Matrix approval granted", wait_key="matrix-approval")
    assert resumed["state"] == "running"
    assert status(task)["wait"] is None
    first_page = on("task_history", task=task, limit=1)
    event, = first_page["events"]
    assert event["type"] == "flow_resume" and event.get("result") == "Matrix approval granted", event
    assert event["previous_state"] == "waiting"
    previous, = on("task_history", task=task, limit=1, cursor=first_page["next_cursor"])["events"]
    assert previous["type"] == "flow_await"

    budget = status(task)["budget_revision"]
    adopted = guarded("flow_budget_adopt", author=OWNER, task=task, used=2, cap=5, if_revision=budget)
    assert adopted["used"] == 2 and adopted["cap"] == 5 and status(task)["budget_revision"] == adopted["revision"]
    reserved = guarded("flow_pass_reserve", author=OWNER, task=task, key="matrix-review", assignment="Check staged bytes", if_revision=adopted["revision"])
    assert status(task)["open_passes"][0]["assignment"] == "Check staged bytes"
    assert not status(other)["open_passes"]
    invalid("flow_pass_assert_idle", "open_passes", project=str(project), task=task)
    assert on("flow_pass_assert_idle", task=other)["idle"]
    guarded("flow_pass_finish", author=OWNER, task=task, key="matrix-review", outcome="Bytes confirmed", if_revision=reserved["revision"])
    assert not status(task)["open_passes"] and on("flow_pass_assert_idle", task=task)["idle"]
    closed = change("flow_close", author=OWNER, outcome="Matrix complete")
    assert closed["state"] == "closed"
    assert status(task)["outcome"] == "Matrix complete" and status(other)["state"] == "absent"


def artifacts(on, guarded, invalid, project, task, other):
    def encode(data):
        return base64.b64encode(data).decode()

    name, first, second = "matrix.bin", b"first immutable bytes", b"second immutable bytes"
    initial = on("artifact_add", author=OWNER, task=task, name=name, bytes_base64=encode(first))["revision"]
    on("artifact_add", author=OWNER, task=other, name=name, bytes_base64=encode(b"different owner"))
    replace = dict(task=task, name=name, bytes_base64=encode(second), size=len(second), sha256=sha256(second).hexdigest(), if_revision=initial)
    current = guarded("artifact_add", author=OWNER, **replace)["revision"]
    assert current > initial
    assert on("artifact_show", task=task, name=name, revision=initial)["sha256"] == sha256(first).hexdigest()
    assert on("artifact_show", task=other, name=name)["sha256"] == sha256(b"different owner").hexdigest()
    assert base64.b64decode(on("artifact_read", task=task, name=name, revision=initial, offset=6, length=9)["bytes_base64"]) == first[6:15]
    assert base64.b64decode(on("artifact_read", task=task, name=name, revision=current)["bytes_base64"]) == second
    upload = guarded("artifact_upload_begin", task=task, name=name, if_revision=current)["upload"]
    payload = b"resumed staged content"
    for offset, chunk in ((0, payload[:7]), (7, payload[7:])):
        assert on("artifact_upload_status", upload=upload)["next_offset"] == offset
        on("artifact_upload_chunk", upload=upload, offset=offset, bytes_base64=encode(chunk), sha256=sha256(chunk).hexdigest())
    finish = dict(upload=upload, size=len(payload), sha256=sha256(payload).hexdigest(), request_key="matrix-finish")
    invalid("artifact_upload_finish", "integrity_error", author=OWNER, project=str(project), **dict(finish, sha256="0" * 64))
    staged = on("artifact_upload_finish", author=OWNER, **finish)
    replayed = on("artifact_upload_finish", author=OWNER, **finish)
    assert replayed == staged
    assert "address" not in staged and staged["task_id"] == task
    assert staged == on("artifact_show",task=task,name=name)
    assert base64.b64decode(on("artifact_read", task=task, name=name, revision=staged["revision"])["bytes_base64"]) == payload

    link = "https://example.invalid/matrix.bin"
    linked = guarded("artifact_link", author=OWNER, task=task, name=name, location=link, if_revision=staged["revision"])
    assert on("artifact_show", task=task, name=name)["location"] == link
    distinct = on("artifact_add", author=OWNER, task=other, name="other.bin", bytes_base64=encode(b"private to other task"))
    assert distinct["name"] == "other.bin"
    assert {r["name"] for r in on("artifact_list", task=task, direct=True)["items"]} == {name}
    assert {r["name"] for r in on("artifact_list", task=other, direct=True)["items"]} == {name, "other.bin"}
    guarded("artifact_remove", author=OWNER, task=task, name=name, if_revision=linked["revision"])
    assert on("artifact_list", task=task, direct=True)["items"] == []
    assert on("artifact_show", task=other, name=name)["sha256"] == sha256(b"different owner").hexdigest()


def search(call, on, invalid, alpha, beta, task, other, remote):
    marker = "MatrixReadNavaid"
    text = f"start {marker} end"
    on("task_update", author=OWNER, task=task, desc=text)
    on("task_update", author=OWNER, task=other, desc=f"other {marker}")
    call("task_update", author=OWNER, project=str(beta), task=remote, desc=f"remote {marker}")
    query = lambda **args: call("search_query", text=marker, mode="exact", verbose=True, **args)["items"]
    global_hits = until(lambda: query(all=True), lambda rows: len(rows) == 3)
    assert {(r["project"], r["task_id"]) for r in global_hits} == {
        (str(alpha), task), (str(alpha), other), (str(beta), remote),
    }
    for mode in ("words", "ranked"):
        result = call("search_query", project=str(alpha), text=marker, mode=mode, limit=1)
        hit, = result["items"]
        assert hit["task"] in {task, other}
        assert marker in on("search_read", hit=hit["hit"])["text"]
    invalid("search_query", "invalid_argument", project=str(alpha), text=marker, mode="hybrid")
    hit, = query(project=str(alpha), task=task)
    assert hit["task_id"] == task and hit["project"] == str(alpha)
    read = on("search_read", hit=hit["hit"], offset=hit["start_byte"], limit=len(marker))
    assert (read["text"], read["revision"], read["digest"]) == (marker, hit["revision"], hit["digest"])
    invalid("search_read", "not_found", project=str(beta), hit=hit["hit"])
    on("task_update", author=OWNER, task=task, desc="The original passage was replaced")
    invalid("search_read", "conflict", project=str(alpha), hit=hit["hit"])
