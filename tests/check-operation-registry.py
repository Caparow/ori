"""Check the CLI, MCP and browser registry against live operations."""
from contextlib import ExitStack, closing
from hashlib import sha256
import base64
import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import sys
import tempfile

from ori_api.ori.api.TaskService_Client import TaskServiceClient
from ori_api.ori.api.taskservice.taskshow.In import In as TaskShow
from support.paging import Chunks
from support.rpc import client

HERE = Path(__file__).resolve().parent
from support.daemon import start_daemon as start
from support.harness import Mcp, invoke
from support.operations import verify as verify_operations
from support.schema import assert_conforms


def check_source_contract():
    source = HERE.parent / "src"
    retired = re.compile(r"\b(legacy_file|list_records|read_record|update_records)\b")
    link_creation = re.compile(r"\b(symlink|symlinkat|symlink_file|symlink_dir)\s*\(")
    for path in sorted(source.rglob("*")):
        if path.suffix not in {".sql", ".js", ".html"}:
            continue
        production = path.read_text()
        for pattern in (retired, link_creation):
            match = pattern.search(production)
            assert match is None, (path, match.group())
        if "admin" in path.parts or "tui" in path.parts:
            for previous in ("Find entries", "Manage entry", "Local terminal user", "Local portal user"):
                assert previous not in production, (path, previous)


def schema(binary, tools):
    assert "task_reconcile" not in tools
    assert len(tools) == 55
    for name in ("task_list", "search_query"):
        assert "conflicted" not in tools[name]["inputSchema"]["properties"]
    assert subprocess.run([binary, "task", "reconcile", "--help"], capture_output=True, timeout=15).returncode
    encoded = json.dumps(list(tools.values()),separators=(",",":"),ensure_ascii=False).encode()
    author_schemas = 15 * 300  # Strict owner or agent/session on each additional writer.
    timeline_filters_and_detail = 750  # Action enum, scope and project artifact detail.
    flow_outputs = 5_500  # State, status, accounting and idle results on ten tools.
    artifact_outputs = 1_650  # Metadata and byte ranges on six tools.
    navigation_and_detail = 250
    # Arguments descendants, tree_context and versions; task_show ancestors, ancestors_omitted and
    # created_at; flow_status since and budget.open; project_status key; artifact_show versions and more.
    portal_read_fields = 800
    recap_tool = 1_800  # Recap (1,759 bytes), separator and timeline description (+31).
    branch_counts = 300  # task_show totals for all decisions, open decisions and current files.
    search_hit_disposition = 46  # Nullable task_disposition on verbose search hits.
    search_hit_flow_fields = 78  # Nullable flow_state and wait_key on search_query hit items.
    task_tags = 2_400  # Tag counts, edits, filters and task/decision tag arrays.
    ergonomics = 2_500  # File sources, batched pass finish, review fields and project removal.
    # project_status more flags, required reviews and per-list limit; artifact file constraints.
    status_and_file_contract = 320
    paged_lists = 450  # Artifact revision pages, the active flow filter and interleaved decisions.
    attention_and_words = 361  # Two list fields, the root attention mode and filter descriptions.
    daemon_read_fields = 4_750  # Resolution, ordered paging, link peers, groups, previews and search ancestry.
    flow_list_unavailable = 171  # Required unavailable array on flow_list pages.
    answer_truncated = 114  # Required boolean on task_decisions and project_status.
    task_receipts = 2_226  # Nine fields on seven task writes.
    child_progress = 195  # Task summaries in task_list, project_status and priority_items.
    task_read_fields = 111  # Project, task ID and byte positions.
    cleanup = 8_264  # Four batch operations and artifact_list.retired.
    status_history = 509  # task_list input and optional bounded history on each summary.
    field_continuations = 7 * 110  # Encoding, offset and total in task_show and six flow responses.
    task_context = 6_097  # Scoped context including decision history flags, section records and two cursors.
    pass_transitions = 3_804 + 3_897  # Start and advance with independent guards, status and receipt.
    flow_start_guard = 492  # Two guard inputs, task detail, flow status and two nested statuses.
    assert len(encoded) <= (51_500 + author_schemas + timeline_filters_and_detail
                            + flow_outputs + artifact_outputs + navigation_and_detail
                            + portal_read_fields + recap_tool + branch_counts
                            + search_hit_flow_fields + search_hit_disposition + task_tags + ergonomics
                            + status_and_file_contract + paged_lists + attention_and_words + daemon_read_fields
                            + flow_list_unavailable + answer_truncated
                            + task_receipts + child_progress + task_read_fields + cleanup + status_history
                            + field_continuations + task_context + pass_transitions + flow_start_guard), len(encoded)
    assert tools["artifact_list"]["inputSchema"]["properties"]["retired"]["type"] == "boolean"
    for name in ("task_update_bulk", "task_delete", "artifact_update", "artifact_delete"):
        tool = tools[name]
        schema = tool["inputSchema"]
        assert set(schema["required"]) == {"author", "project", "items"}
        items = schema["properties"]["items"]
        assert items["type"] == "array" and items["minItems"] == 1
        row = items["items"]
        assert row["type"] == "object" and not row["additionalProperties"]
        required = {"task", "if_revision"} if name.startswith("task_") else {"name", "if_revision"}
        if name == "artifact_update":
            required.add("new_name")
        assert set(row["required"]) == required
        assert set(row["properties"]) == required | {"task"}
        revision = row["properties"]["if_revision"]
        assert (revision["type"], revision["minimum"], revision["maximum"]) == ("integer", 0, 2**63 - 1)
        result = tool["outputSchema"]
        if name.endswith("_delete"):
            assert set(result["required"]) == {"project","dry_run","tasks","artifacts","versions","cleanup_pending"}
            assert result["properties"]["snapshot"]["type"] == "string"
        else:
            assert set(result["required"]) == {"project","updated"}
    hit = tools["search_query"]["outputSchema"]["properties"]["items"]["items"]["properties"]
    assert hit["ancestors"]["items"]["required"] == ["id", "title"]
    assert hit["ancestors_omitted"]["type"] == "integer"
    assert hit["source"]["enum"] == ["stored", "linked"]
    assert hit["task_archived"] == {"type": ["boolean", "null"]}, hit.keys()
    for field in ("flow_state", "wait_key", "task_disposition"):
        assert hit[field] == {"type": ["string", "null"]}, hit
    for name in ("task_add","task_update"):
        assert "free_response" not in tools[name]["inputSchema"]["properties"]
    assert "archived" not in tools["task_list"]["inputSchema"]["properties"]
    for field in ("archived", "blocking", "history"):
        assert tools["search_query"]["inputSchema"]["properties"][field]["type"] == "boolean"
    archive = tools["task_archive"]["inputSchema"]["properties"]
    assert "disposition" not in archive and "cancelled" in archive["archive_disposition"]["enum"]
    for name, fields, excluded in (
        ("task_read", ["text","eof","next_cursor"], "next_offset"),
        ("search_read", ["text","total_bytes","next_offset"], "next_cursor"),
        ("flow_status", ["state","budget_revision","budget","open_passes","wait","next"], "idle"),
        ("flow_pass_assert_idle", ["idle","task_id"], "revision"),
        ("flow_pass_reserve", ["used","adopted","cap","deadline","key","receipt","revision"], "state"),
        ("flow_pause", ["state","previous_state","checkpoint","next","wait","outcome"], "budget"),
    ):
        output = tools[name]["outputSchema"]
        assert set(fields) <= set(output["required"]) <= output["properties"].keys()
        assert excluded not in output["properties"]
    for name in ("artifact_link","artifact_show","artifact_add","artifact_upload_finish","artifact_remove"):
        output=tools[name]["outputSchema"]
        assert {"source","location","revision","size","sha256"} <= set(output["required"])
        for field in ("size","sha256"):
            assert "null" in output["properties"][field]["type"]
    detail=tools["task_show"]["outputSchema"]["properties"]
    for name in ("task_list", "project_status"):
        for collection in (["items", "priority_items"] if name == "project_status" else ["items"]):
            row = tools[name]["outputSchema"]["properties"][collection]["items"]["properties"]
            assert ("status_history" in row) == (name == "task_list"), (name, collection)
            for field in ("child_done", "child_total"):
                assert row[field]["type"] == "integer", row
    for name in ("task_add", "task_update", "task_note", "task_answer", "task_move", "task_archive", "task_reopen"):
        receipt = tools[name]["outputSchema"]["properties"]
        assert {"project", "type", "archived", "parent", "disposition", "answer",
                "chosen_option", "answerer", "resolution"} <= receipt.keys(), name
        assert "previous_status" not in receipt
    assert {"project", "task_id", "offset", "total"} <= tools["task_read"]["outputSchema"]["properties"].keys()
    assert "branch_counts" in tools["task_show"]["outputSchema"]["required"]
    branch = detail["branch_counts"]
    assert set(branch["required"]) == {"tasks", "decisions", "open_decisions", "artifacts"}
    for field in branch["required"]:
        assert branch["properties"][field] == {"type": "integer", "minimum": 0}
    assert detail["requirements"] == {"type":"array","items":{"type":"string"}}
    assert set(("status","next","needs_input","continuations","acceptance","position","working_revision")) <= detail.keys()
    assert detail["ancestors"]["items"]["required"] == ["id","title"] and "null" in detail["created_at"]["type"]
    assert detail["ancestors_omitted"]["type"] == "integer"
    assert tools["timeline"]["inputSchema"]["properties"]["descendants"]["type"] == "boolean"
    task_list = tools["task_list"]["inputSchema"]
    assert task_list["properties"]["exclude_decisions"]["type"] == "boolean"
    assert [name for name, tool in tools.items() if "include_status_history" in tool["inputSchema"]["properties"]] == ["task_list"]
    assert task_list["properties"]["include_status_history"]["type"] == "boolean"
    assert "include_status_history" not in task_list.get("required", [])
    summary = tools["task_list"]["outputSchema"]["properties"]["items"]["items"]
    assert "status_history" not in summary["required"]
    history = summary["properties"]["status_history"]
    assert history["type"] == "object" and set(history["required"]) == {"changes", "current", "truncated"}
    for field in ("current", "truncated"):
        assert history["properties"][field]["type"] == "boolean"
    changes = history["properties"]["changes"]
    assert changes["type"] == "array" and changes["maxItems"] == 32
    change = changes["items"]
    assert change["type"] == "object" and set(change["required"]) == {"status", "recorded_at"}
    assert change["properties"]["status"]["enum"] == ["planned", "in-progress", "blocked", "paused", "closed"]
    assert set(change["properties"]["recorded_at"]["type"]) == {"string", "null"}
    for name in ("task_list", "search_query"):
        assert tools[name]["inputSchema"]["properties"]["tag"]["minItems"] == 1
    assert set(tools["task_tags"]["outputSchema"]["required"]) == {"items", "unavailable"}
    assert detail["tags"]["maxItems"] == 16
    assert "exclude_decisions" not in task_list.get("required", [])
    assert task_list["properties"]["words"]["minLength"] == 1
    assert "words" not in task_list.get("required", [])
    assert task_list["properties"]["attention"]["enum"] == ["needs_input", "blocked", "in_progress", "in_progress_roots"]
    flow_list = tools["flow_list"]["inputSchema"]
    assert flow_list["properties"]["attention"]["enum"] == ["waiting"]
    assert "attention" not in flow_list.get("required", [])
    flows = tools["flow_list"]["outputSchema"]
    assert set(flows["required"]) == {"items", "unavailable"}
    failures = flows["properties"]["unavailable"]
    assert failures["type"] == "array" and failures["items"]["type"] == "object"
    assert set(failures["items"]["required"]) == {"project", "error"}
    assert "next_project" not in flows["properties"]
    assert [name for name, tool in tools.items() if "exclude_decisions" in tool["inputSchema"]["properties"]] == ["task_list", "task_tags"]
    assert "context" in tools["task_list"]["outputSchema"]["properties"]["items"]["items"]["required"]
    assert tools["task_list"]["inputSchema"]["properties"]["tree_context"]["type"] == "boolean"
    assert tools["artifact_show"]["inputSchema"]["properties"]["versions"]["type"] == "boolean"
    assert {"limit","cursor"} <= tools["artifact_show"]["inputSchema"]["properties"].keys()
    shown = tools["artifact_show"]["outputSchema"]
    assert {"versions","more","next_cursor"} <= shown["properties"].keys() - set(shown["required"])
    assert "next_cursor" not in tools["artifact_add"]["outputSchema"]["properties"]
    guarded = {name for name, tool in tools.items() if "if_flow_start_event" in tool["inputSchema"]["properties"]}
    assert guarded == {"flow_pass_reserve", "flow_pass_finish"}
    for name in guarded:
        request = tools[name]["inputSchema"]
        assert "if_flow_start_event" not in request["required"]
        assert request["properties"]["if_flow_start_event"]["minLength"] == 1
    for name in ("task_show", "flow_status", "flow_start_pass", "flow_pass_advance"):
        output = tools[name]["outputSchema"]["properties"]
        if "flow" in output:
            output = output["flow"]["properties"]
        assert set(output["flow_start_event"]["type"]) == {"string", "null"}
    status_budget = tools["flow_status"]["outputSchema"]["properties"]["budget"]
    assert "open" in status_budget["required"] and "since" in tools["flow_status"]["outputSchema"]["properties"]
    assert "open" not in tools["flow_pass_reserve"]["outputSchema"]["properties"]
    for name in ("task_add", "task_update"):
        assert tools[name]["inputSchema"]["properties"]["disposition"]["enum"] == ["completed", "rejected"]
    assert "project_activity" not in tools
    for key in ("outputSchema", "annotations"):
        assert tools["recap"][key] == tools["timeline"][key]
    output = tools["timeline"]["outputSchema"]
    assert set(output["properties"]) == set(output["required"]) == {"items", "unavailable", "next_cursor"}, output
    filters = tools["timeline"]["inputSchema"]["properties"]
    recap = tools["recap"]["inputSchema"]
    assert "groups" not in recap["properties"]
    assert tools["timeline"]["inputSchema"] == {
        **recap, "properties": {**recap["properties"], "groups": filters["groups"]}}
    assert "minItems" not in filters["groups"] and "flows" in filters["groups"]["items"]["enum"]
    previews = tools["task_decisions"]["outputSchema"]["properties"]["items"]["items"]
    assert {"option_previews","desc_truncated","options_total"} <= set(previews["required"])
    for summary in (previews, tools["project_status"]["outputSchema"]["properties"]["decisions_open"]["items"]):
        assert "answer_truncated" in summary["required"]
        assert summary["properties"]["answer_truncated"]["type"] == "boolean"
    assert "kind" not in filters and filters["event"]["minItems"] == 1
    kinds = filters["event"]["items"]["enum"]
    assert "status" in kinds and "paused" not in kinds and "log" in kinds
    assert "reconcile" not in kinds
    dashboard = tools["project_status"]["outputSchema"]
    assert {"flow_states","priority_items","last_activity_at","items","projects","next_cursor"} <= set(dashboard["required"])
    assert {"project","key","generation"} <= dashboard["properties"].keys() - set(dashboard["required"])
    assert "null" in dashboard["properties"]["last_activity_at"]["type"]
    assert set(tools["flow_status"]["inputSchema"]["properties"]) == {"project", "task"}
    adoption = tools["flow_budget_adopt"]
    assert "root" in adoption["description"] and "once" in adoption["description"]
    assert "YYYY-MM-DDTHH:MM:SSZ" in adoption["inputSchema"]["properties"]["deadline"]["description"]
    paths = set()
    for name,t in tools.items():
        path=t["title"]
        assert path.replace(" ","_").replace("-","_") == name, (name,path)
        assert path not in paths; paths.add(path)
        assert t["annotations"]["readOnlyHint"] == (name in {
            "project_list","project_resolve","project_status","timeline","recap","task_show","task_list","task_projects","task_tags","task_decisions",
            "task_context","task_history","task_links","task_read","search_query","search_read","flow_list","flow_status",
            "flow_pass_assert_idle","artifact_upload_status","artifact_list","artifact_show","artifact_read",
        }), name
        assert t["annotations"]["destructiveHint"] == (name in {
            "task_update_bulk", "task_delete", "artifact_update", "artifact_delete",
            "project_remove", "task_update", "task_answer", "task_move", "task_archive", "task_reopen",
            "task_unlink", "artifact_add", "artifact_upload_finish",
            "artifact_link", "artifact_remove", "flow_start", "flow_pause", "flow_await",
            "flow_resume", "flow_close", "flow_budget_adopt", "flow_pass_finish", "flow_start_pass", "flow_pass_advance",
        }), (name, t["annotations"])
        assert t["annotations"]["idempotentHint"] == (t["annotations"]["readOnlyHint"] or name == "project_add"), name
        assert t["outputSchema"]["type"]=="object" and t["outputSchema"]["properties"], name
        p=t["inputSchema"]["properties"]
        help_text=subprocess.check_output([binary,*path.split(),"--help"],text=True, timeout=15)
        flags = set(re.findall(r"--[a-z0-9-]+", help_text))
        if "project" in p:
            scope = "Exact project root" if name in ("project_add", "project_remove") else "Project directory or a subdirectory"
            assert scope in help_text, (name, help_text)
        for k,v in p.items():
            assert v.get("description"), (name,k)
            flag="--"+k.replace("_","-")
            if k=="author": expected=["--owner","--author","--session"]
            elif k=="relation": expected=["--relation","--blocks","--duplicates","--relates"]
            elif k=="state" and name=="task_decisions": expected=["--state","--open","--answered","--any"]
            elif k in ("options","targets","tags","add_tags","remove_tags","items"): expected=[flag[:-1]]
            else: expected=[flag]
            assert set(expected) <= flags,(name,k,expected,help_text)
            if k=="cursor":assert v.get("type")=="string",(name,k,v)
            if name == "search_query" and k in ("severity", "finding_status", "type", "status", "flow_state",
                                                 "source_kind", "storage", "decision_state", "field"):
                assert v["type"] == "array" and v["minItems"] == 1 and v["items"]["enum"], k
            elif k in ("severity","finding_status","disposition","type","state","flow_state","mode","relation"):
                assert "enum" in v,(name,k)
            if k in ("limit","length"):assert "maximum" in v,(name,k)
    assert set(n.split()[0] for n in paths)=={"project","task","artifact","flow","search","timeline","recap"}
    print(f"{len(tools)} tools, {len(encoded)} bytes", flush=True)


def compact_mutations(mcp, project, destination):
    def op(name, **args):
        return mcp.call(name, project, **args)
    def saved(key):
        filename = project / ".ori/ledger.db"
        with closing(sqlite3.connect(filename.as_uri() + "?mode=ro", uri=True)) as db:
            return json.loads(db.execute("SELECT result FROM native_receipts WHERE key=?", (key,)).fetchone()[0])

    owner = {"kind":"owner"}
    title = "水🚀" * 3500
    task = op("task_add", type="task", title=title, desc="Inspection " * 340,
              author=owner, request_key="long-title")
    assert task == saved("long-title") and len(task["title"]) <= 121 and task["title"].endswith("…")
    detail = op("task_show", task=task["id"])
    part = next(c for c in detail["continuations"] if c["field"] == "/title")
    actual = detail["title"]
    cursor = part["cursor"]
    progress = Chunks(part)
    while cursor:
        chunk = op("task_read", task=task["id"], cursor=cursor)
        progress.accept(cursor, chunk)
        actual += chunk["text"]
        cursor = chunk["next_cursor"]
    assert actual == title
    edit = dict(task=task["id"], status="paused", reason="Inspect", request_key="compact-edit")
    receipt = op("task_update", author={"kind":"owner"}, **edit)
    op("task_update", author={"kind":"owner"}, task=task["id"], title="Renamed after edit")
    update_reply = op("task_update", author={"kind":"owner"}, **edit)
    assert update_reply == saved("compact-edit") == receipt
    assert len(json.dumps(receipt, ensure_ascii=False).encode()) < 1536

    question = op("task_add", type="decision", title="Where?", author=owner)
    args = dict(task=question["id"], answer=title, author={"kind":"agent","agent":title,"session":title},
                request_key="compact-answer")
    answer = op("task_answer", **args)
    assert answer == saved("compact-answer") and answer["answer"] == receipt["title"]
    assert answer["answerer"] == dict(kind="agent", agent=answer["answer"], session=answer["answer"])
    distinct = op("task_add", type="decision", title="Who?", author=owner)
    writer = dict(kind="agent", agent="Agent " + title, session="Session " + title)
    recorded = op("task_answer", task=distinct["id"], answer="Answer " + title, author=writer)
    assert recorded["answer"] == ("Answer " + title)[:120] + "…"
    assert recorded["answerer"] == dict(kind="agent", agent=writer["agent"][:120] + "…",
                                        session=writer["session"][:120] + "…")
    op("task_reopen", author={"kind":"owner"}, task=question["id"], reason="Replay check")
    replayed = op("task_answer", **args)
    assert replayed == answer
    assert op("task_show", task=question["id"])["resolution"] == "open"

    log = op("task_log", task=task["id"], text=title, author=owner, request_key="compact-log")
    assert log["event_id"] == saved("compact-log")["event_id"] and "event" not in saved("compact-log")
    op("task_add", parent=task["id"], type="sub_task", title="Child", author=owner)
    move = dict(task=task["id"], to_project=str(destination), root=True, request_key="compact-move")
    result = op("task_move", author={"kind":"owner"}, **move)
    assert len(result["mapping"]) == 2 and "desc" not in result
    mcp.call("task_update", destination, author={"kind":"owner"}, task=result["id"], title="Destination changed")
    move_reply = op("task_move", author={"kind":"owner"}, **move)
    assert move_reply == result
    with closing(sqlite3.connect((destination / ".ori/ledger.db").as_uri()+"?mode=ro",uri=True)) as db:
        assert result in [json.loads(r[0]) for r in db.execute("SELECT result FROM subtree_move_receipts")]
    for i in range(10):
        op("task_note",task=question["id"],text=f"Checked note {i}",author=owner)
    reply = mcp.send("tools/call", {"name":"timeline","arguments":{"project":str(project),"task":question["id"],"limit":10}})
    assert len(reply["structuredContent"]["items"]) == 10 and reply["structuredContent"]["next_cursor"]
    assert "Checked note 9" in reply["content"][0]["text"]
    assert {item["task_title"] for item in reply["structuredContent"]["items"]} == {question["title"]}
    size = len(json.dumps(reply, ensure_ascii=False, separators=(",",":")).encode())
    task_title_term = 10 * len(',"task_title":'.encode() + json.dumps(question["title"]).encode())
    assert size < 4050 + task_title_term, size


def verify(binary,root):
    check_source_contract()
    with ExitStack() as stack:
        cli=start(stack,str(binary),root/"registry",os.environ)
        m=Mcp(cli)
        declarations = m.send("tools/list",{})["tools"]
        tools={v["name"]:v for v in declarations}
        assert len(declarations) == len(tools)
        schema(binary,tools)
        authored = set()
        def call(tool,**args):
            response=m.send("tools/call",{"name":tool,"arguments":args})
            val=response["structuredContent"]
            assert not response.get("isError"),(tool,args,val)
            assert_conforms(tools[tool], response)
            if "author" in args:
                authored.add(tool)
            return val
        def invalid(tool,code,**args):
            out=m.send("tools/call",{"name":tool,"arguments":args})
            assert out["isError"] and out["structuredContent"]["code"]==code,(tool,out)
            assert out["structuredContent"]["fix"]
            return out["structuredContent"]
        a,b=(root/s for s in ("alpha","beta"))
        for p in (a,b):
            p.mkdir(); call("project_add",project=str(p),key="TST")
        assert call("project_resolve", directory=str(a)) == {"registered": True, "root": str(a)}
        assert set(call("project_list")["projects"])=={str(a),str(b)}
        spare = root / "spare"
        spare.mkdir()
        call("project_add", project=str(spare))
        registered = call("project_list")
        for options, operation, arguments in [
            ([], "project_remove", {}),
            (["--project", ""], "project_remove", {}),
            (["--project", "."], "project_status", {"project": str(spare)}),
            (["--project", "."], "project_status", {"all": True}),
        ]:
            result = subprocess.run([*cli, *options, "mcp", "call", operation, json.dumps(arguments)],
                                    cwd=spare, capture_output=True, timeout=15)
            assert result.returncode == 2 and not result.stdout, result
            assert call("project_list") == registered
        assert json.loads(invoke(cli, spare, "--project", ".", "mcp", "call", "project_status",
                                 '{"all":false}'))["project"] == str(spare)
        assert json.loads(invoke(cli, spare, "mcp", "call", "project_status", "{}"))["project"] == str(spare)
        project_remove_reply = invoke(cli, spare, "--project", ".", "mcp", "call", "project_remove",
                                 "{}")
        assert json.loads(project_remove_reply) == {"project": str(spare), "removed": True}
        call("project_add", project=str(spare))
        project_remove_reply = call("project_remove", project=str(spare))
        assert project_remove_reply == {"project":str(spare), "removed":True}
        assert (spare / ".ori" / "ledger.db").is_file()
        invalid("project_remove", "unregistered_project", project=str(spare))
        p=str(a); owner={"kind":"owner"}
        empty_status = call("project_status", project=p)
        assert empty_status["last_activity_at"] is None and empty_status["priority_items"] == []
        assert empty_status["project"] == p and empty_status["flow_states"] == {}
        empty_workspace = call("project_status", all=True)
        assert not {"project","generation"}.intersection(empty_workspace) and empty_workspace["flow_states"] == {}
        note=lambda tool,**args: call(tool,project=p,**args)
        def user(*args):return json.loads(invoke(cli,a,*args,"--json"))
        one=user("task","add","--type","task","--title","Scope")
        rid=one["id"]
        assert "notes" not in one and note("task_show",task=rid)["author"]==owner
        missing_session = invalid("task_add","invalid_argument",project=p,title="New",type="task")
        assert "session" in missing_session["message"]
        invalid("task_update","invalid_argument",author={"kind":"owner"}, project=p,task=rid,severity="catastrophic")
        invalid("task_reconcile", "not_found", project=p, task=rid)
        invalid("task_list", "invalid_argument", project=p, conflicted=True)
        invalid("task_list", "invalid_argument", project=p, words="   ")
        invalid("task_list", "invalid_argument", all=True, attention="in_progress_roots")
        invalid("flow_list", "invalid_argument", project=p, attention="blocked")
        invalid("task_list", "invalid_argument", project=p, archived=False)
        for args in (dict(tree_context=True), dict(tree_context=True, type="task", root=True)):
            reply = invalid("task_list", "invalid_argument", all=True, **args)
            assert "unavailable" not in reply, reply
        invalid("task_list", "invalid_argument", project=p, blocking="yes")
        invalid("task_list", "invalid_argument", project=p, exclude_decisions="true")
        invalid("task_list", "invalid_argument", project=p, include_status_history="true")
        assert note("task_list", include_status_history=True)["items"][0]["status_history"]["current"]
        invalid("task_archive", "invalid_argument", project=p, task=rid, author=owner, disposition="cancelled")
        for field in ("archived","history","blocking"):
            for value in ("yes","no"):
                invalid("search_query", "invalid_argument", project=p, text="x", **{field:value})
        invalid("search_query", "invalid_argument", project=p, text="test", conflicted="yes")
        invalid("timeline", "invalid_argument", project=p, event=["reconcile"])
        invalid("timeline", "invalid_argument", project=p, event=["created"], groups=[])
        invalid("timeline", "invalid_argument", project=p, groups=["unknown"])
        assert not note("timeline", groups=[])["items"]
        for name in ("task_list", "task_decisions"):
            invalid(name, "invalid_argument", project=p, project_order=[])
            invalid(name, "invalid_argument", all=True, project_order=[p, p])
            assert "unavailable" in tools[name]["outputSchema"]["required"]
        invalid("task_decisions", "invalid_argument", all=True, project_order=[], interleave=True, state="open")
        invalid("task_decisions", "invalid_argument", project=p, direct=True)
        user("task","note",rid,"Design accepted")
        assert note("task_show",task=rid)["notes"][-1]=={"text":"Design accepted","author":owner}
        failure=subprocess.run([*cli,"task","note",rid,"x","--author","A"],cwd=a,capture_output=True, timeout=15)
        assert failure.returncode!=0 and b"--session" in failure.stderr
        q=user("task","add","--type","decision","--title","Pick","--parent",rid,"--option","same","--option","same")["id"]
        chosen = user("task","answer",q,"2")
        assert chosen["chosen_option"]==2
        user("task","reopen",q,"--reason","Check wording")
        literal=user("task","answer",q,"--answer","2")
        assert literal["answer"]=="2" and literal["chosen_option"] is None
        note("task_update",task=rid,status="in-progress",desc="Coverage details",reason="Start review",author=owner)
        assert note("task_show",task=rid)["desc"]=="Coverage details"
        history=note("task_history",task=rid,status=["in-progress"])
        assert [e["new_status"] for e in history["events"]]==["in-progress"],history
        assert history["events"][0]["description"]=="Start review",history
        body="a界bc"+"字"*4200
        user("task","log",rid,body)
        row=note("timeline",event=["log"],task=rid)["items"][0]
        cursor=row["cursor"]
        current=note("task_read",task=rid,cursor=cursor,limit=256)
        text=current["text"]
        progress = Chunks()
        while current["next_cursor"]:
            previous = current["next_cursor"]
            current=note("task_read",task=rid,cursor=current["next_cursor"],limit=5000)
            progress.accept(previous, current)
            text+=current["text"]
        assert json.loads(text)["text"] == body
        at=text.encode().index("界".encode())
        part=note("task_read",task=rid,cursor=cursor,offset=at,limit=3)
        assert part["text"]=="界" and part["offset"]==at, part
        invalid("task_read","invalid_argument",project=p,task=rid,cursor=cursor,offset=at+1,limit=3)
        invalid("task_read","invalid_argument",project=p,task=rid,cursor=cursor,offset=at,limit=2)
        data=[b"first revision\n",b"second revision\x00\xff\n"]; rev=None
        for num,blob in enumerate(data):
            file=a/f"input-{num}";file.write_bytes(blob)
            args=["artifact","add",str(file),"--name","example.bin"]
            if rev is not None:args+=["--if-revision",str(rev)]
            rev=user(*args)["revision"]
            shown = note("artifact_show",name="example.bin",revision=rev)
            assert shown["source"] == "stored" and shown["size"] == len(blob)
            assert shown["sha256"] == sha256(blob).hexdigest() and "items" not in shown
            part=note("artifact_read",name="example.bin",revision=rev)
            assert base64.b64decode(part["bytes_base64"])==blob
            dest=a/f"saved-{num}"
            user("artifact","save","example.bin","--revision",str(rev),"-o",str(dest))
            assert dest.read_bytes()==blob
            if num==0:first_rev=rev
        shown = [note("artifact_show", name="example.bin", versions=True, limit=1)]
        shown.append(note("artifact_show", name="example.bin", versions=True, limit=1, cursor=shown[0]["next_cursor"]))
        assert [[row["revision"] for row in page["versions"]] for page in shown] == [[rev], [first_rev]], shown
        assert [page["more"] for page in shown] == [True, False] and shown[1]["next_cursor"] is None, shown
        for args in (dict(limit=1), dict(cursor=shown[0]["next_cursor"]), dict(limit=1, versions=False)):
            invalid("artifact_show", "invalid_argument", project=p, name="example.bin", **args)
        first_copy=a/"historical";user("artifact","save","example.bin","--revision",str(first_rev),"-o",str(first_copy))
        assert first_copy.read_bytes()==data[0]
        link = note("artifact_link",author=owner, location="https://example.org/evidence/base.txt")
        assert link["name"] == "base.txt" and link["source"] == "linked"
        assert link["sha256"] is None and link["size"] is None and "items" not in link
        begin=note("artifact_upload_begin",name="part.dat")
        blob=b"part";digest=sha256(blob).hexdigest()
        note("artifact_upload_chunk",upload=begin["upload"],offset=0,bytes_base64=base64.b64encode(blob).decode(),sha256=digest)
        assert note("artifact_upload_status",upload=begin["upload"])["next_offset"]==len(blob)
        fin=note("artifact_upload_finish",author={"kind":"owner"}, upload=begin["upload"],size=len(blob),sha256=digest)
        assert "address" not in fin and "task_id" not in fin and fin == note("artifact_show", name="part.dat")
        finish_reply = note("artifact_upload_finish", author=owner, upload=begin["upload"], size=len(blob),sha256=digest)
        assert fin == finish_reply
        add = dict(name="project.dat", bytes_base64=base64.b64encode(blob).decode(), author=owner, request_key="project-add")
        for source in ({}, {"bytes_base64":"YQ=="}, {"file":str(a / "source"), "bytes_base64":"YQ=="}):
            invalid("artifact_add", "invalid_argument", project=p, author=owner, **source)
        direct = note("artifact_add", **add)
        artifact_add_reply = note("artifact_add", **add)
        assert direct == artifact_add_reply == note("artifact_show", name=add["name"])
        assert "address" not in direct and "task_id" not in direct
        removed = note("artifact_remove",author=owner, name="part.dat",if_revision=fin["revision"])
        assert removed["revision"] == fin["revision"] < removed["retired_revision"]
        moved=note("task_move",author={"kind":"owner"}, task=q,to_project=str(b),root=True)
        assert moved["mapping"] and any(entry["destination_project"]==str(b) for entry in moved["mapping"]),moved
        other=call("task_add",project=str(b),type="defect",title="Held finding",severity="high",author=owner)
        assert note("flow_status", task=rid)["budget"] is None
        for args in (dict(limit=1), dict(cursor="opaque")):
            invalid("flow_status","invalid_argument", project=p, task=rid, **args)
        adoption = note("flow_budget_adopt",author={"kind":"owner"}, task=rid,used=0,cap=2)
        status = note("flow_status", task=rid)
        assert status["budget"] == {"used":0, "adopted":0, "cap":2, "deadline":None, "open":0}
        assert status["budget_revision"] == adoption["revision"] and "items" not in status
        invalid("flow_pass_reserve", "invalid_transition", author={"kind":"owner"}, project=p, task=rid, key="review", assignment="Read evidence")
        note("flow_start",author={"kind":"owner"}, task=rid)
        assert [r["id"] for r in call("task_list",all=True,flow_state="running")["items"]]==[rid]
        assert [r["id"] for r in call("task_list",all=True,view="findings")["items"]]==[other["id"]]
        finding=call("task_show",project=str(b),task=other["id"])
        assert finding["severity"]=="high" and finding["finding_kind"]=="defect" and "finding" not in finding and "state" not in finding
        revision=note("task_show",task=rid)["revision"]
        note("task_update",author={"kind":"owner"}, task=rid,title="Next work",if_revision=revision)
        err=invalid("task_update","conflict",author={"kind":"owner"}, project=p,task=rid,title="Stale edit",if_revision=revision)
        assert err["detail"]["current_revision"]>revision and "title" in err["detail"]["changed_fields"]
        empty=note("task_add",type="task",title="No description",desc="",author=owner)["id"]
        archived=note("task_archive",author={"kind":"owner"}, task=empty,archive_disposition="cancelled")
        assert archived["title"] == "No description"
        reopen_reply = note("task_reopen",author={"kind":"owner"}, task=empty,reason="Current")
        assert archived["archived"] and not reopen_reply["archived"]
        review=note("task_add",type="decision",parent=empty,title="Ready?",author=owner)
        decision_rows = call("task_decisions", all=True, text="Ready?", state="open")["items"]
        assert [row["id"] for row in decision_rows] == [review["id"]]
        merged = dict(all=True, state="open", interleave=True)
        assert call("task_decisions", text="Ready?", **merged)["items"] == decision_rows
        cli_rows = json.loads(subprocess.check_output([*cli, "task", "decisions", "--all", "--open", "--interleave",
                                                       "--text", "Ready?", "--json"], cwd=a, timeout=15))["items"]
        assert cli_rows == decision_rows, cli_rows
        for args in (dict(project=p, state="open", interleave=True), dict(all=True, interleave=True),
                     {**merged, "state": "any"}, {**merged, "task": review["id"]}):
            invalid("task_decisions", "invalid_argument", **args)
        work_rows = call("task_list", all=True, text="No description", type="task")["items"]
        assert [row["id"] for row in work_rows] == [empty]
        note("task_answer",task=review["id"],answer="Yes",author=owner)
        note("task_reopen",author={"kind":"owner"}, task=review["id"],reason="Changed")
        assert note("task_history",task=review["id"])["events"][0]["author"] == owner
        def current(task):
            return note("task_show", task=task)["revision"]
        source_revision, target_revision = current(rid), current(empty)
        edge = dict(task=rid, relation="relate", targets=[empty])
        receipt = note("task_link", author={"kind":"owner"}, **edge, if_revision=source_revision, request_key="guarded-link")
        assert receipt["items"]
        replayed = note("task_link", author={"kind":"owner"}, **edge, if_revision=source_revision, request_key="guarded-link")
        assert replayed == receipt
        linked = current(rid)
        assert linked > source_revision and current(empty) > target_revision
        note("task_link", author={"kind":"owner"}, **edge, if_revision=linked)
        assert current(rid) == linked
        stale = invalid("task_unlink", "conflict", author={"kind":"owner"}, project=p, **edge, if_revision=source_revision)
        assert stale["detail"] == {"current_revision":linked,"changed_fields":["links"]}
        listed = note("task_links",task=rid)["items"]
        assert [row["edge"] for row in listed] == receipt["items"]
        assert listed[0]["peer"]["id"] == empty
        unlinked = note("task_unlink", author={"kind":"owner"}, **edge, if_revision=linked)
        assert unlinked["items"] == receipt["items"]
        assert current(rid) > linked and not note("task_links",task=empty)["items"]
        note("flow_pass_reserve",author={"kind":"owner"}, task=rid,key="review",assignment="Read evidence")
        invalid("flow_pass_assert_idle","open_passes",project=p,task=rid)
        note("flow_pass_finish",author={"kind":"owner"}, task=rid,key="review",outcome="Checked")
        assert_idle_reply = note("flow_pass_assert_idle",task=rid)
        assert assert_idle_reply["idle"]
        paused = note("flow_pause",author={"kind":"owner"}, task=rid,checkpoint="weighed",next="review")
        assert paused["state"]=="paused"
        note("flow_resume",author={"kind":"owner"}, task=rid)
        wait=note("flow_await",author={"kind":"owner"}, task=rid,reason="Choose",wait_key="choice")
        assert wait["wait"]["reason"]=="Choose"
        note("flow_resume",author={"kind":"owner"}, task=rid,answer="Go",wait_key="choice")
        closed = note("flow_close",author={"kind":"owner"}, task=rid,outcome="Done")
        assert closed["state"]=="closed"
        branch=note("task_add",type="task",title="Release",author=owner)["id"]
        child=note("task_add",type="sub_task",parent=branch,title="Review trace",author=owner)["id"]
        def matching(**filters):
            return [r["id"] for r in note("task_list",text="Review trace",**filters)["items"]]
        assert matching(view="current")==[branch,child]
        note("task_update",author={"kind":"owner"}, task=child,status="closed",disposition="rejected",reason="Hold")
        assert not matching(view="current") and not matching(active=True)
        assert matching(view="all")==[branch,child]
        note("task_update",author={"kind":"owner"}, task=child,status="paused",reason="Reopened")
        assert matching(view="current")==[branch,child] and matching(active=True)==[branch,child]
        unregistered=root/"unregistered"
        unregistered.mkdir()
        for tool in ("project_status","task_list","task_show","task_context","artifact_list","artifact_show"):
            selectors={"task":rid} if tool in ("task_show", "task_context") else {"name":"unknown"} if tool=="artifact_show" else {}
            reply=invalid(tool,"unregistered_project",project=str(unregistered),**selectors)
            assert "project add" in reply["fix"]
        tasks = client(m.url[:-4], TaskServiceClient)
        task = tasks.taskShow_json(TaskShow(project=p, task=rid)).task
        expected = call("task_show", project=p, task=rid)
        assert task.project == expected["project"] and task.id == expected["id"]
        assert task.title == expected["title"] and task.status == expected["status"]
        assert task.revision == expected["revision"]
        assert task.needsInput == expected["needs_input"]
        counts = task.counts.model_dump()
        counts["child_done"] = counts.pop("childDone")
        counts["child_total"] = counts.pop("childTotal")
        assert counts == expected["counts"], (counts, expected["counts"])
        assert task.branchCounts.tasks == expected["branch_counts"]["tasks"]
        assert task.branchCounts.openDecisions == expected["branch_counts"]["open_decisions"]
        assert call("project_status",all=True,priorities=True)["priority_items"]
        scoped = note("project_status", priorities=True)
        assert scoped["last_activity_at"] and scoped["flow_states"]["closed"]
        compact_mutations(m, a, b)
        verify_operations(call, invalid, cli, root)
        writes = {n for n, t in tools.items() if "author" in t["inputSchema"]["properties"]}
        assert authored == writes, sorted(writes - authored)
        print("canonical CLI/MCP/HTTP calls, scope, attribution, byte ranges, revisions, transfer and staging verified",flush=True)

if __name__=="__main__":
    with tempfile.TemporaryDirectory() as tmp:
        verify(Path(sys.argv[1]).resolve(strict=True),Path(tmp).resolve())
