"""Guard pass debits and completions across a divergent restore and reparenting."""
from contextlib import ExitStack, closing
import json
from pathlib import Path
import sqlite3
import sys
from tempfile import TemporaryDirectory
from urllib.error import HTTPError

from ori_api.ori.api.FlowService_Client import FlowServiceClient
from ori_api.ori.api.flowservice.flowpassfinish.In import In as Finish
from ori_api.ori.api.flowservice.flowpassreserve.In import In as Reserve
from support.backup import backup
from support.harness import connect, invoke
from support.rpc import client


def start(api, project, title, author):
    task = api.call("task_add", project, type="task", title=title, author=author)["id"]
    api.call("flow_start", project, task=task, author=author)
    api.call("flow_budget_adopt", project, task=task, used=0, author=author)
    detail = api.call("task_show", project, task=task)
    flow = api.call("flow_status", project, task=task)
    assert flow["flow_start_event"] == detail["flow_start_event"]
    return task, flow["flow_start_event"], detail["revision"], flow["budget_revision"]


def unchanged_on_conflict(api, project, name, args):
    def snapshot():
        task = args["task"]
        uri = (project / ".ori/ledger.db").as_uri() + "?mode=ro"
        with closing(sqlite3.connect(uri, uri=True)) as db:
            receipts = db.execute("SELECT key,signature,result FROM native_receipts ORDER BY key").fetchall()
        return (api.call("project_status", project)["generation"], receipts,
                api.call("task_show", project, task=task), api.call("flow_status", project, task=task),
                api.call("task_history", project, task=task))

    before = snapshot()
    api.call(name, project, error="conflict", **args)
    assert snapshot() == before, name
    flows = client(api.url.removesuffix("/mcp"), FlowServiceClient)
    guard = dict(project=str(project), task=args["task"], key=args["key"], author=dict(args["author"], agent=None, session=None),
                 ifFlowStartEvent=args["if_flow_start_event"], ifRevision=args["if_revision"], requestKey=args.get("request_key"))
    try:
        if name == "flow_pass_reserve":
            flows.flowPassReserve(Reserve(**guard, assignment=args["assignment"]))
        else:
            flows.flowPassFinish(Finish(**guard, outcome=args["outcome"], ifTaskRevision=args["if_task_revision"],
                                        note=args["note"], next={"value": args["next"]}))
    except HTTPError as error:
        with error:
            assert error.code == 409 and json.load(error)["code"] == "conflict"
    else:
        raise AssertionError(f"{name}: stale Compact request succeeded")
    assert snapshot() == before, name


def restore(binary, root):
    project = root / "project"
    project.mkdir()
    db = project / ".ori/ledger.db"
    fork = root / "fork.db"
    owner = {"kind": "owner"}
    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "state")
        invoke(cli, project, "project", "add")
        backup(db, fork)
        task, original, revision, budget = start(api, project, "First", owner)
        reserve = dict(task=task, author=owner, key="review", assignment="Inspect", request_key="reserve",
                       if_flow_start_event=original, if_revision=budget)
        first = api.call("flow_pass_reserve", project, **reserve)
        finish = dict(task=task, author=owner, key="review", outcome="Done", request_key="finish",
                      if_flow_start_event=original, if_revision=first["revision"], if_task_revision=revision,
                      note="Review complete", next="Publish")
    backup(fork, db)
    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "state")
        other, current, task_rev, budget_rev = start(api, project, "Replacement", owner)
        assert (task, revision, budget) == (other, task_rev, budget_rev) and current != original
        assert current in invoke(cli, project, "task", "show", task)
        assert current in invoke(cli, project, "flow", "status", task)
        unchanged_on_conflict(api, project, "flow_pass_reserve", reserve)
        reserved = json.loads(invoke(cli, project, "flow", "pass", "reserve", task, "--key", "review",
                                     "--assignment", "Inspect", "--request-key", "reserve", "--if-revision", str(budget),
                                     "--if-flow-start-event", current, "--json"))
        assert reserved["revision"] == first["revision"] and reserved["used"] == 1
        unchanged_on_conflict(api, project, "flow_pass_finish", finish)
        finished = json.loads(invoke(cli, project, "flow", "pass", "finish", task, "--key", "review",
                                     "--outcome", "Done", "--request-key", "finish", "--if-revision", str(first["revision"]),
                                     "--if-task-revision", str(revision), "--if-flow-start-event", current,
                                     "--note", "Review complete", "--next", "Publish", "--json"))
        after = api.call("task_context", project, task=task)
        assert after["flow"]["budget"]["open"] == 0 and after["task"]["next"] == "Publish"
    with ExitStack() as stack:
        _, api = connect(stack, binary, root / "state")
        for name, request, expected in [("flow_pass_reserve", reserve, reserved), ("flow_pass_finish", finish, finished)]:
            assert api.call(name, project, **dict(request, if_flow_start_event=current)) == expected
            unchanged_on_conflict(api, project, name, request)
        assert api.call("task_context", project, task=task) == after


def reparent(binary, root):
    source, destination = root / "source", root / "destination"
    owner = {"kind": "owner"}
    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "state")
        for project in (source, destination):
            project.mkdir()
            invoke(cli, project, "project", "add")
        donor, prior, _, _ = start(api, source, "Donor", owner)
        task, pin, _, budget = start(api, destination, "Linked root", owner)
        target = api.call("task_move", source, task=donor, to_project=str(destination), root=True, author=owner)["id"]
        moved = api.call("flow_status", destination, task=target)
        assert moved["budget_revision"] == budget and not moved.get("flow_start_event")
        request = dict(key="round", assignment="Check", if_revision=budget, author=owner)
        unchanged_on_conflict(api, destination, "flow_pass_reserve", dict(request, task=target, if_flow_start_event=prior))
        api.call("task_move", destination, task=task, parent=target, author=owner)
        child = api.call("flow_status", destination, task=task)
        assert child["budget_revision"] == budget and child["flow_start_event"] == pin
        unchanged_on_conflict(api, destination, "flow_pass_reserve", dict(request, task=task, if_flow_start_event=pin))
        assert api.call("flow_pass_reserve", destination, task=task, **request)["used"] == 1


if __name__ == "__main__":
    binary = str(Path(sys.argv[1]).resolve(strict=True))
    with TemporaryDirectory() as directory:
        restore(binary, Path(directory).resolve())
        reparent(binary, Path(directory).resolve())
    print("Guarded pass restore, replay, transfer and reparenting verified")
