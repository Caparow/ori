"""Public field, filter, ranking and source-read contracts on an isolated ledger."""
import base64
from contextlib import ExitStack
from datetime import datetime, timedelta, timezone
import os
from pathlib import Path
import re
import sys
import tempfile

from support.paging import Pages
from support.daemon import start_daemon as start
from support.harness import Mcp, invoke
from support.search import until


def check(binary, directory):
    project = directory / "fixture"
    project.mkdir()
    with ExitStack() as stack:
        cli = start(stack, binary, directory / "home", os.environ)
        invoke(cli, project, "project", "add")
        api = Mcp(cli)

        def call(tool, **args):
            return api.call(tool, project, **args)

        def exact(text, **filters):
            return call("search_query", text=text, mode="exact", **filters)["items"]

        def ready(marker):
            until(lambda: call("search_query", text=marker, mode="exact"),
                  lambda page: page["items"] and not page["partial"])

        owner = {"kind": "owner"}
        author = {"kind": "agent", "agent": "AgentProbe", "session": "SessionProbe"}
        root = call("task_add", type="task", title="Shared TitleProbe", desc="DescProbe Shared",
                    acceptance="AcceptProbe", position="PositionProbe", assignee="AssigneeProbe",
                    next="NextProbe", working_revision="RevisionProbe", author=author,
                    lens="LensProbe", verdict="changes_requested", revision_reviewed="ReviewedProbe",
                    tags=["TagProbe", "Blue"], request_key="ReceiptProbe")["id"]
        call("task_update", author={"kind":"owner"}, task=root, status="blocked", reason="StatusProbe")
        child = api.add_task(project, "Shared ChildProbe", "Child body", kind="pull_request",
                             parent=root, pr_url="https://example.org/PrProbe", assignee="Other")
        moved = api.add_task(project, "Moved", "Body", parent=root)
        call("task_move", author={"kind":"owner"}, task=moved, parent=child)
        call("task_link", author={"kind":"owner"}, task=root, targets=[child], relation="relate")
        defect = api.add_task(project, "FindingProbe", "Details", kind="defect", parent=child,
                              affected=child, severity="critical", evidence="EvidenceProbe",
                              blocking=True, finding_status="Open")
        archived = call("task_add", type="task", title="ArchivedProbe", desc="Body", author=owner)["id"]
        call("task_archive", task=archived, author=owner, archive_disposition="cancelled", reason="ArchiveReason")
        for _ in range(2):
            call("task_note", task=root, text="NoteProbe", author=owner)
        log = call("task_log", task=root, text="LogProbe", author=author, lens="LogLens")
        question = call("task_add", type="decision", title="QuestionProbe", parent=root,
                        options=["OptionProbe", "OptionProbe"], author=owner)["id"]
        decision = call("task_add", type="decision", title="Decision", parent=root,
                        author=owner)["id"]
        answer = dict(task=decision, answer="AnswerProbe", author=owner)
        call("task_answer", reason="OldReason", **answer)
        call("task_reopen", task=decision, reason="ReopenReason", author=owner)
        call("task_answer", reason="ReasonProbe", **answer)

        deadline = "2400-02-29T23:59:59Z"
        call("flow_budget_adopt", author={"kind":"owner"}, task=root, used=0, cap=2, deadline=deadline)
        call("flow_start", author={"kind":"owner"}, task=child)
        call("flow_pass_reserve", author={"kind":"owner"}, task=child, key="PassProbe", assignment="AssignmentProbe")
        call("flow_pass_finish", author={"kind":"owner"}, task=child, key="PassProbe", outcome="PassOutcome")
        call("flow_await", author={"kind":"owner"}, task=child, reason="WaitReason", wait_key="WaitKey",
             checkpoint="CheckpointProbe", next="HandoffProbe")
        call("flow_resume", author={"kind":"owner"}, task=child, wait_key="WaitKey", answer="ResultProbe")
        call("flow_close", author={"kind":"owner"}, task=child, outcome="CloseOutcome")
        call("artifact_add", author={"kind":"owner"}, task=root, name="NameProbe", filename="FilenameProbe.txt",
             bytes_base64=base64.b64encode(b"FileProbe").decode())
        call("artifact_link", author={"kind":"owner"}, name="Shared", location="https://example.org/LocationProbe")
        decoy = call("task_add", type="decision", title="Unrelated", author=owner)["id"]
        ready("FileProbe")

        assert exact("LogLens", field=["lens"], task=root)
        inventory = {
            root: dict(id=root, tag="#tagprobe", title="TitleProbe", description="DescProbe", note="NoteProbe",
                       next="NextProbe", acceptance="AcceptProbe", position="PositionProbe",
                       assignee="AssigneeProbe", working_revision="RevisionProbe", author="agent",
                       lens="LensProbe", verdict="changes_requested", revision_reviewed="ReviewedProbe",
                       agent="AgentProbe", session="SessionProbe", type="task", status="blocked",
                       previous_status="planned", status_description="StatusProbe", log="LogProbe",
                       relation="relate", target=child, deadline=deadline, name="NameProbe",
                       filename="FilenameProbe.txt", file="FileProbe"),
            child: dict(pr_url="PrProbe", checkpoint="CheckpointProbe", wait_key="WaitKey",
                        wait_reason="WaitReason", next="HandoffProbe", result="ResultProbe",
                        state="closed", pass_key="PassProbe", assignment="AssignmentProbe",
                        outcome="CloseOutcome"),
            moved: dict(origin=root, destination=child),
            defect: dict(finding_kind="defect", finding_status="Open", severity="critical",
                         affected=child, evidence="EvidenceProbe"),
            question: dict(question="QuestionProbe", option="OptionProbe"),
            decision: dict(answer="AnswerProbe", reason="ReasonProbe"),
            archived: dict(disposition="cancelled"),
        }
        tools = api.send("tools/list", {})["tools"]
        schema = next(t["inputSchema"] for t in tools if t["name"] == "search_query")
        fields = {k for values in inventory.values() for k in values}
        # References have no public writer. Locations also cover ownerless artifacts below.
        assert fields | {"reference", "location", "requirements"} == set(schema["properties"]["field"]["items"]["enum"])
        for task, values in inventory.items():
            for field, text in values.items():
                rows = exact(text, task=task, owner_only=True, field=[field])
                assert rows and all((h["field"], h["task"]) == (field, task) for h in rows), (field, rows)
                if task == child:
                    assert all(h["flow_state"] == "closed" and h["wait_key"] is None for h in rows), rows
                assert not exact(text, task=decoy, owner_only=True, field=[field]), (task, field)
                wrong = "log" if field == "title" else "title"
                assert not exact(text, task=task, owner_only=True, field=[wrong]), (field, text)
        assert [h["task"] for h in exact("FileProbe", tag=["blue", "TagProbe"])] == [root]
        assert not exact("FileProbe", tag=["blue", "missing"])
        assert not exact("LocationProbe", tag=["blue"])
        assert not exact("ReceiptProbe") and not exact("working_revision")
        for text in ("OptionProbe", "NoteProbe"):
            pair = exact(text, verbose=True)
            assert len(pair) == len({h["hit"] for h in pair}) == 2, pair
            assert all(h["start_byte"] == 0 and h["end_byte"] == len(text) for h in pair)
            assert all(call("search_read", hit=h["hit"])["text"] == text for h in pair)
        for history in (True, False):
            assert len(exact("AnswerProbe", history=history, decision_state=["answered"])) == 1
        for text in ("OldReason", "ReopenReason", "ArchiveReason", "PassOutcome"):
            assert len(exact(text)) == 1, text

        shared = exact("Shared", task=root)
        assert sorted((h["task"], h["field"]) for h in shared) == sorted([
            (root, "title"), (root, "description"), (child, "title")])
        assert len(exact("Shared", task=root, owner_only=True)) == 2
        filters = dict(task=root, field=["title", "description"], status=["planned", "blocked"],
                       type=["task", "pull_request"], assignee=["Other", "AssigneeProbe"])
        assert exact("Shared", **filters) == shared
        assert [h["task"] for h in exact("Shared", **dict(filters, status=["planned"]))] == [child]
        assert not exact("Shared", **dict(filters, status=["planned"], type=["task"]))
        negative = dict(source_kind=["entry"], severity=["low"], finding_status=["Closed"],
                        decision_state=["answered"], storage=["linked"], flow_state=["running"],
                        field=["file"], archived=False, blocking=False,
                        artifact=["missing"], session=["missing"], agent=["missing"])
        for marker, args in [
            ("LogProbe", dict(agent=["AgentProbe"], session=["SessionProbe"], source_kind=["log"])),
            ("FindingProbe", dict(blocking=True, severity=["critical"], finding_status=["Open"])),
            ("ArchivedProbe", dict(archived=True)),
            ("QuestionProbe", dict(decision_state=["open"])),
            ("AssignmentProbe", dict(flow_state=["closed"], source_kind=["pass"])),
            ("FileProbe", dict(storage=["managed"], artifact=["NameProbe"])),
            ("LocationProbe", dict(storage=["url"], field=["location"])),
        ]:
            assert len(exact(marker, **args)) == 1, marker
            for key in args:
                assert not exact(marker, **{**args, key: negative[key]}), (marker, key)
        assert not exact("ArchivedProbe", active_only=True)
        closed = call("task_add", type="task", title="ClosedProbe", desc="Body", status="closed", author=owner)["id"]
        ready("ClosedProbe")
        visible = dict(active_only=False, archived=False)
        assert [h["task"] for h in exact("ClosedProbe", **visible)] == [closed]
        assert not exact("ArchivedProbe", **visible)
        assert [h["task"] for h in exact("ArchivedProbe", active_only=False, archived=True)] == [archived]
        project_owned, = exact("LocationProbe", **visible)
        assert project_owned["source"] == "linked"
        location = "storage/" + "a" * 64 + "/PathProbe.txt"
        path = project / location
        path.parent.mkdir(parents=True)
        path.write_text("External file")
        link = call("artifact_link", author=owner, name="Path example", location=location)
        ready("PathProbe")
        linked, = exact("PathProbe", field=["location"], storage=["linked"])
        assert linked["source"] == "linked"
        call("artifact_link", author=owner, name="Path example", location="https://example.org/ReplacementProbe",
             if_revision=link["revision"])
        ready("ReplacementProbe")
        old, = exact("PathProbe", history=True, field=["location"], storage=["linked"])
        assert old["source"] == "linked"
        assert project_owned["field"] == "location" and "task" not in project_owned, project_owned
        assert not exact("LocationProbe", active_only=False, archived=True)
        flagged = exact("ArchivedProbe", active_only=False, archived=True, verbose=True)
        assert flagged and all(h["task_archived"] is True for h in flagged), flagged
        flagged = exact("ClosedProbe", active_only=False, archived=False, verbose=True)
        assert flagged and all(h["task_archived"] is False for h in flagged), flagged
        flagged = exact("Shared", task=root, verbose=True)
        assert flagged and all(h["task_archived"] is False for h in flagged), flagged
        flagged = exact("LocationProbe", active_only=False, archived=False, verbose=True)
        assert flagged and all(h["task_archived"] is None for h in flagged), flagged
        for archived_filter in (True, False):
            tied = exact("Probe", active_only=False, archived=archived_filter, verbose=True, limit=100)
            owned = [h for h in tied if h.get("task")]
            assert owned and all(h["task_archived"] is archived_filter for h in owned), (archived_filter, owned)
        assert not exact("LocationProbe", task=root)
        assert not exact("LocationProbe", type=["task"])
        assert not exact("LocationProbe", field=["file"])
        recorded = datetime.fromisoformat(log["event"]["recorded_at"].replace("Z", "+00:00"))
        instant = recorded.astimezone(timezone(timedelta(hours=3))).isoformat()
        later = (recorded + timedelta(microseconds=1)).isoformat()
        assert len(exact("LogProbe", since=instant, until=later)) == 1
        assert not exact("LogProbe", until=instant) and not exact("LogProbe", since=later)
        assert not exact("LocationProbe", since="1970-01-01T00:00:00Z")
        assert not exact("LocationProbe", until=deadline)

        raw = "α🙂abaaba\nababa\nABA\ná🙂aba"
        scan = api.add_task(project, "BoundaryProbe", raw)
        ready("BoundaryProbe")
        assert not call("search_query", mode="regex", text=r"BoundaryProbe\s*α")["items"]
        for mode, pattern in [("exact", "aba"), ("regex", "^α🙂aba"),
                              ("regex", r"ba\na"), ("regex", "x*")]:
            matches = re.finditer(re.escape(pattern) if mode == "exact" else pattern, raw)
            spans = [(len(raw[:m.start()].encode()), len(raw[:m.end()].encode())) for m in matches]
            page = call("search_query", mode=mode, text=pattern, field=["description"],
                        task=scan, verbose=True, limit=100)
            actual = [(h["start_byte"], h["end_byte"]) for h in page["items"]]
            assert actual == spans, (pattern, actual, spans)
        compact = call("search_query", text="abaaba", mode="exact", context=1)
        assert set(compact) == {"items", "next_cursor", "partial", "unavailable_count"}
        hit, = compact["items"]
        assert hit == dict(type="task", field="description", task=scan, hit=hit["hit"], line=1,
                           flow_state=None, wait_key=None, truncated=True, text="🙂abaaba\n"), hit
        assert exact("abaaba", context=0)[0]["text"] == "abaaba"
        other = directory / "other"
        other.mkdir()
        invoke(cli, other, "project", "add")
        api.call("search_read", other, hit=hit["hit"], error="not_found")
        call("search_read", hit="garbage", error="cursor_invalid")
        call("task_update", author={"kind":"owner"}, task=scan, desc="Replacement")
        call("search_read", hit=hit["hit"], error="conflict")

        report = project / "large.txt"
        match = "FirstMarker\nSecondMarker"
        prefix = "Opening\n" + "Ж" * 524288
        report.write_text(prefix + match + "尾" * 100)
        call("artifact_link", author={"kind":"owner"}, task=root, name="large", location=str(report))
        ready("SecondMarker")
        for mode, text in [("exact", match), ("regex", r"FirstMarker\s+SecondMarker")]:
            row, = call("search_query", mode=mode, text=text, verbose=True,
                        storage=["linked"], field=["file"])["items"]
            assert row["start_byte"] == len(prefix.encode()) > 1048576
            centered = call("search_read", hit=row["hit"], limit=128)
            assert centered["offset"] > 1_000_000 and match in centered["text"], centered
            first = call("search_read", hit=row["hit"], limit=128, offset=0)
            assert first["text"].startswith("Opening\n") and first["next_offset"] == 128
        report.write_text("Changed")
        call("search_read", hit=row["hit"], error="conflict")

        explicit = [api.add_task(project, f"FilterProbe {index}", "Details", kind="defect", blocking=False)
                    for index in range(2)]
        omitted = api.add_task(project, "FilterProbe omitted", "Details", kind="defect")
        positive = api.add_task(project, "FilterProbe positive", "Details", kind="defect", blocking=True)
        ready("FilterProbe positive")
        for args, expected in [({}, {*explicit, omitted, positive}), ({"blocking":False}, set(explicit)),
                               ({"blocking":True}, {positive})]:
            for tool, key in (("task_list","id"), ("search_query","task")):
                filters = dict(text="FilterProbe", limit=1, **args)
                if tool == "search_query":
                    filters.update(mode="exact", field=["title"], archived=False, history=False)
                pages_seen = Pages(len(expected))
                found = []
                while True:
                    page = call(tool, **filters)
                    pages_seen.accept(page["items"], page["next_cursor"])
                    found.extend(row[key] for row in page["items"])
                    if not page["next_cursor"]:
                        break
                    filters["cursor"] = page["next_cursor"]
                assert len(found) == len(expected) and set(found) == expected, (tool, args, found)

        phrase = "amber amber cobalt"
        for i in range(130):
            api.add_task(project, f"Noise {i}", "amber " * 8)
        reverse = api.add_task(project, "Reversed", "cobalt amber " + "filler " * 60)
        ordered = api.add_task(project, "Ordered", "amber cobalt " + "filler " * 30)
        best = api.add_task(project, "Phrase", "amber " + "filler " * 100 + phrase)
        ready(phrase)
        query = dict(text=phrase, field=["description"], verbose=True)
        words = call("search_query", mode="words", limit=100, **query)
        assert words["lexical_matches"] == 133
        tail = call("search_query", mode="words", limit=100, cursor=words["next_cursor"], **query)
        positions = [h["task"] for h in words["items"] + tail["items"]]
        assert len(positions) == len(set(positions)) == 133 and positions.index(best) >= 128
        ranked = call("search_query", limit=4, **query)
        first, second, third, partial = ranked["items"]
        assert first["task"] == best and {second["task"], third["task"]} == {reverse, ordered}
        assert first["start_byte"] == len("amber " + "filler " * 100), first
        assert "cobalt" not in partial["text"]
        api.add_task(project, "ExactProbe", "ExactProbe ExactProbe")
        call("task_add", type="decision", title="ExactProbe", author=owner)
        call("artifact_link", author={"kind":"owner"}, name="ExactProbe", location="https://example.org/boost")
        api.add_task(project, "Id competitor", f"{root} {root}")
        ready("Id competitor")
        assert {h["field"] for h in call("search_query", text="ExactProbe", limit=3)["items"]} == {
            "title", "question", "name"}
        assert call("search_query", text=root, limit=1)["items"][0]["field"] == "id"

if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-search-fields-") as tmp:
        check(str(Path(sys.argv[1]).resolve()), Path(tmp).resolve())
        print("Search field inventory, filters, ranking, raw scans and pinned reads passed")
