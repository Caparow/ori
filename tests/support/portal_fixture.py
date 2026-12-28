"""Seed an isolated daemon with the four projects and the history the portal suites assert.

`dates` values are second-precision UTC; the daemon returns nanosecond strings, so suites compare parsed instants.
"""
import argparse
import base64
from contextlib import ExitStack
from datetime import datetime, timedelta, timezone
import json
import os
from pathlib import Path
import subprocess
import sys

if __name__ == "__main__":
    sys.path.insert(0, str(Path(__file__).resolve().parents[1]))

from support import static_snapshot as snapshot
from support.paging import Pages
from support.daemon import RESERVED_PORTS, start_daemon
from support.harness import Mcp

IMPORT_TIMEOUT = 15  # `ori project import` of the snapshot.
PAGE_LIMIT = 100  # Largest timeline page; one more row than this always spans two pages.
PREVIEW_BYTES = 1024  # src/ledger/timeline/detail.rs PREVIEW_BYTES
PAST_DAYS = (1, 2, 9)
DEADLINE_DAYS = 4
BUDGET_CAP = 8
FINISHED_PASSES = 3
OPEN_DECISIONS_BCN = 8
OPEN_DECISIONS_ATL = 4
CONTEXT_CHARACTERS = 600  # Longer than the 512 characters a decision preview shows.
OPTION_COUNT = 25
CHAIN_ANCESTORS = 17  # One more than the 16 ancestors a task path lists before omitting the rest.
MANY_BLOCK_TARGETS = 5
AGENT_SESSIONS = (("harbour-reviewer", "rv-session-5c1e9a"), ("tide-planner", "tp-session-8d24f3"))


def owner():
    return {"kind": "owner"}


def agent(index):
    name, session = AGENT_SESSIONS[index]
    return {"kind": "agent", "agent": name, "session": session}


def instant(moment):
    return moment.isoformat(timespec="seconds").replace("+00:00", "Z")


class Admin:
    """Seed project and workspace records through MCP."""

    def __init__(self, cli):
        self.mcp = Mcp(cli)

    def call(self, operation, /, **args):
        reply = self.mcp.send("tools/call", {"name": operation, "arguments": args})
        assert not reply.get("isError"), (operation, args, reply)
        return reply["structuredContent"]

    def add(self, project, kind, title, author, **fields):
        return self.call("task_add", project=project, type=kind, title=title, author=author, **fields)["id"]

    def store(self, project, name, content, author, **scope):
        return self.call("artifact_add", project=project, name=name, filename=name, author=author,
                         bytes_base64=base64.b64encode(content.encode()).decode(), **scope)

    def events(self, **scope):
        """Every event in scope: the default selection excludes logs, so logs are read separately."""
        items = []
        for selection in ({}, {"event": ["log"]}):
            pages_seen = Pages(PAGE_LIMIT * 10)
            page = self.call("timeline", limit=PAGE_LIMIT, **scope, **selection)
            items += page["items"]
            while page["next_cursor"] is not None:
                page = self.call("timeline", limit=PAGE_LIMIT, cursor=page["next_cursor"], **scope, **selection)
                pages_seen.accept(page["items"], page["next_cursor"])
                items += page["items"]
        return items


def import_history(cli, project, directory, start, timeline_days):
    """Import requirements and past-dated notes and logs; return the dated event IDs and the undated log ID."""
    root, child = "import-root", "import-child"
    rows = [snapshot.entry(root, "Import the harbour specification", status="in-progress",
                              desc="Imported from the previous tracker.",
                              requirements=["Every berth has a depth survey.", "Charts use metres."]),
            snapshot.entry(child, "Review the imported soundings", parent=root,
                              requirements=["Soundings are dated."])]
    dated = {}
    for days in PAST_DAYS:
        at = instant(start - timedelta(days=days))
        for record in ("note", "log"):
            text = f"Imported {record} recorded {days} days before the fixture started."
            rows.append({"record": record, "owner": root, "text": text, "recorded_at": at, "author": agent(0)})
            dated[text] = at
    if timeline_days:
        at = instant(start - timedelta(days=1))
        for number in range(24):
            rows.append({"record": "note", "owner": root, "recorded_at": at, "author": agent(number % 2),
                         "text": f"Depth survey {number + 1}. Review the soundings before publishing the chart."})
    undated = "Imported log without a recorded date."
    rows.append({"record": "log", "owner": root, "text": undated, "author": agent(1)})
    source = snapshot.write(directory / "snapshot", rows)
    result = subprocess.run([*cli, "project", "import", str(source), "--json"], cwd=project,
                            capture_output=True, text=True, timeout=IMPORT_TIMEOUT)
    assert result.returncode == 0, (result.stderr, result.stdout)
    return dated, undated


def seed(admin, cli, directory, start, timeline_days):
    paths = {name: directory / name for name in ("BCN", "ATL", "ATL2", "HRB")}
    projects = {name: str(path) for name, path in paths.items()}
    for path in paths.values():
        path.mkdir()
    for name, key in (("BCN", "BCN"), ("ATL", "ATL"), ("ATL2", "ATL"), ("HRB", "HRB")):
        admin.call("project_add", project=projects[name], key=key)
    bcn, atl, atl2 = projects["BCN"], projects["ATL"], projects["ATL2"]
    dated, undated = import_history(cli, bcn, directory, start, timeline_days)
    imported = {row["title"]: row["id"] for row in
                admin.call("task_list", project=bcn, view="all", limit=PAGE_LIMIT)["items"]}
    spec = imported["Import the harbour specification"]
    sentence = "Measured the channel depth at every buoy. "
    long_text = sentence * (PREVIEW_BYTES // len(sentence) + 1)
    for number in range(1, PAGE_LIMIT + 2):
        admin.call("task_note", project=bcn, task=spec, text=f"Survey note {number}.", author=agent(number % 2))
        admin.call("task_log", project=bcn, task=spec, text=f"Survey log entry {number}.", author=owner())
    admin.call("task_note", project=bcn, task=spec, text="Long survey note. " + long_text, author=owner())
    admin.call("task_log", project=bcn, task=spec, text="Long survey log. " + long_text, author=agent(0))

    root = admin.add(bcn, "task", "Release the harbour beacon", owner(), status="in-progress",
                     desc="Ship the beacon firmware and its light sequence.", next="Verify the light sequence.",
                     assignee="Harbour engineer")
    milestone = admin.add(bcn, "milestone", "Commission the lantern", agent(0), parent=root, status="in-progress")
    pass_child = admin.add(bcn, "sub_task", "Calibrate the lens", agent(0), parent=milestone, status="in-progress")
    wait_child = admin.add(bcn, "sub_task", "Confirm the light characteristic", agent(1), parent=milestone,
                           status="in-progress")
    defect = admin.add(bcn, "defect", "Lantern rotation drifts", agent(0), parent=root, severity="high",
                       blocking=True, evidence="Rotation timer drifts by two seconds an hour.")
    admin.call("task_update", project=bcn, task=defect, status="blocked", reason="Waiting for the replacement motor.",
               author=agent(0))
    relate = admin.add(bcn, "task", "Order spare lantern parts", owner(), parent=root)
    admin.call("task_link", project=bcn, task=defect, relation="block", targets=[pass_child], author=owner())
    admin.call("task_link", project=bcn, task=defect, relation="relate", targets=[relate], author=agent(1))
    blocks_many = admin.add(bcn, "defect", "Replace the harbour power feed", owner(), blocking=True, assignee="Electrician",
                            severity="medium", evidence="The feed trips under the berth load.")
    targets = [admin.add(bcn, "task", f"Rewire berth {n}", owner(), parent=blocks_many)
               for n in range(1, MANY_BLOCK_TARGETS + 1)]
    admin.call("task_link", project=bcn, task=blocks_many, relation="block", targets=targets, author=owner())
    blocks_parent = admin.add(bcn, "defect", "Approve the feed shutdown", owner(), parent=blocks_many, blocking=True,
                              severity="critical", evidence="The shutdown has no approval.")

    sha256 = []
    stored_name, url_name, path_name, project_name = ("beacon-report.txt", "Light characteristic chart",
                                                      "Lantern drawings", "harbour-plan.md")
    first = admin.store(bcn, stored_name, "Beacon report, first draft.\n", owner(), task=root)
    second = admin.store(bcn, stored_name, "Beacon report, reviewed.\n", agent(0), task=root,
                         if_revision=first["revision"])
    sha256 += [first["sha256"], second["sha256"]]
    admin.call("artifact_link", project=bcn, task=root, name=url_name,
               location="https://example.test/charts/beacon", author=owner())
    admin.call("artifact_link", project=bcn, task=milestone, name=path_name,
               location=str(paths["BCN"] / "drawings" / "lantern.pdf"), author=agent(1))
    sha256.append(admin.store(bcn, project_name, "# Harbour plan\nThe lantern goes on berth 1.\n", owner())["sha256"])

    deadline = instant(start + timedelta(days=DEADLINE_DAYS))
    admin.call("flow_start", project=bcn, task=root, author=agent(0))
    admin.call("flow_budget_adopt", project=bcn, task=root, used=0, cap=BUDGET_CAP, deadline=deadline, author=owner())
    for number in range(1, FINISHED_PASSES + 1):
        key = f"round-{number}"
        admin.call("flow_pass_reserve", project=bcn, task=root, key=key, assignment=f"Review sequence {number}.",
                   author=agent(0))
        admin.call("flow_pass_finish", project=bcn, task=root, key=key, outcome=f"Sequence {number} accepted.",
                   author=agent(0))
    admin.call("flow_start", project=bcn, task=pass_child, author=agent(0))
    open_pass = "lens-check"
    admin.call("flow_pass_reserve", project=bcn, task=pass_child, key=open_pass, assignment="Check the lens focus.",
               author=agent(0))
    admin.call("flow_start", project=bcn, task=wait_child, author=agent(1))
    wait_key = "harbour-master-reply"
    admin.call("flow_await", project=bcn, task=wait_child, reason="Harbour master confirms the characteristic.",
               wait_key=wait_key, author=agent(1))
    closed_flow = admin.add(bcn, "task", "Test the fog signal", owner())
    admin.call("flow_start", project=bcn, task=closed_flow, author=agent(1))
    admin.call("flow_close", project=bcn, task=closed_flow, outcome="Fog signal tested and accepted.", author=agent(1))
    paused = admin.add(bcn, "task", "Survey the north pier", owner(), status="paused")
    admin.call("flow_start", project=bcn, task=paused, author=agent(1))
    admin.call("flow_pause", project=bcn, task=paused, checkpoint="Pier sections 1-4 surveyed.", author=agent(1))

    decisions = [admin.add(bcn, "decision", f"Which lamp supplier for berth {n}?", agent(n % 2), parent=root,
                           desc="Compare delivery times.", options=["Northlight", "Harbourlamp"])
                 for n in range(1, OPEN_DECISIONS_BCN + 1)]
    sentence = "The berth lights must stay visible in fog. "
    context = (sentence * (CONTEXT_CHARACTERS // len(sentence) + 1))[:CONTEXT_CHARACTERS]
    many_options = admin.add(bcn, "decision", "Which berth gets the first lantern?", agent(0), parent=milestone,
                             desc=context, options=[f"Berth {n}" for n in range(1, OPTION_COUNT + 1)])
    written_open = admin.add(bcn, "decision", "What colour should the night beacon use?", agent(1), parent=wait_child)
    duplicate_labels = admin.add(bcn, "decision", "Which report should we publish?", agent(0), parent=root,
                                 options=["First report", "Revised report", "Revised report"])
    answered = admin.add(bcn, "decision", "Which mounting bracket should ship?", agent(0), parent=milestone,
                         options=["Steel", "Aluminium"])
    admin.call("task_answer", project=bcn, task=answered, answer=1, reason="Steel survives the salt spray.",
               author=owner())
    written = admin.add(bcn, "decision", "Who signs off the lantern test?", agent(1), parent=milestone)
    admin.call("task_answer", project=bcn, task=written, answer="The harbour master.\nThe deputy signs if absent.",
               author=owner())

    archived = admin.add(bcn, "task", "Retire the old foghorn", owner())
    admin.call("task_archive", project=bcn, task=archived, archive_disposition="completed",
               reason="Replaced by the beacon.", author=owner())
    closed = admin.add(bcn, "task", "Paint the lighthouse door", agent(1), parent=root)
    admin.call("task_update", project=bcn, task=closed, status="closed", disposition="completed",
               reason="Second coat dried.", author=agent(1))
    chain = [admin.add(bcn, "task", "Chain level 0", owner())]
    for level in range(1, CHAIN_ANCESTORS + 1):
        chain.append(admin.add(bcn, "task", f"Chain level {level}", owner(), parent=chain[-1]))

    atl_root = admin.add(atl, "task", "Chart the approach channel", owner(), status="in-progress",
                         next="Mark the outer buoys.")
    atl_milestone = admin.add(atl, "milestone", "Dredge the approach", agent(1), parent=atl_root)
    admin.call("task_update", project=atl, task=atl_milestone, status="blocked", reason="Dredger is in dry dock.",
               author=agent(1))
    admin.call("flow_start", project=atl, task=atl_root, author=agent(1))
    admin.call("flow_pause", project=atl, task=atl_root, checkpoint="Outer buoys charted.", author=agent(1))
    atl_decisions = [admin.add(atl, "decision", f"Which buoy marks turn {n}?", agent(1), parent=atl_root,
                               options=["Port", "Starboard"])
                     for n in range(1, OPEN_DECISIONS_ATL + 1)]
    moving = admin.add(bcn, "task", "Transfer the tide tables", owner())
    sha256.append(admin.store(bcn, "tide-tables.csv", "time,height\n06:00,3.2\n", agent(0), task=moving)["sha256"])
    moved = admin.call("task_move", project=bcn, task=moving, root=True, to_project=atl, author=owner())

    atl2_root = admin.add(atl2, "task", "Rebuild the outer breakwater", owner())
    admin.call("task_update", project=atl2, task=atl2_root, status="blocked", reason="Storm season closes the site.",
               author=owner())

    events = admin.events(all=True)
    imported_events = {item["text"]: item["event_id"] for item in events
                       if item["type"] in ("note", "log") and item["task_id"] == spec and item["text"] in
                       (*dated, undated)}
    ids = {
        "BCN": {"spec": spec, "spec_child": imported["Review the imported soundings"], "root": root,
                "milestone": milestone, "pass_child": pass_child, "wait_child": wait_child, "defect": defect,
                "relate": relate, "blocks_many": blocks_many, "block_targets": targets,
                "blocks_parent": blocks_parent, "paused": paused, "closed_flow": closed_flow, "decisions": decisions,
                "many_options": many_options, "written_open": written_open, "duplicate_labels": duplicate_labels,
                "answered": answered, "written": written, "archived": archived, "closed": closed, "chain": chain,
                "moved_from": moving, "undated_log": imported_events[undated], "open_pass": open_pass,
                "wait_key": wait_key},
        "ATL": {"root": atl_root, "milestone": atl_milestone, "decisions": atl_decisions, "moved_to": moved["id"]},
        "ATL2": {"root": atl2_root},
    }
    dates = {"start": instant(start), "deadline": deadline,
             "events": {imported_events[text]: at for text, at in dated.items()}}
    artifacts = {"stored": {"name": stored_name, "task": root}, "url": {"name": url_name, "task": root},
                 "path": {"name": path_name, "task": milestone}, "project": {"name": project_name, "task": None}}
    known = {"eventIds": [item["event_id"] for item in events], "sha256": sha256,
             "sessions": [session for _, session in AGENT_SESSIONS]}
    return {"projects": projects, "ids": ids, "sessions": dict(AGENT_SESSIONS), "dates": dates, "artifacts": artifacts,
            "known": known}


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--search-vectors", choices=["usearch"])
    parser.add_argument("--timeline-days", action="store_true")
    args = parser.parse_args()
    binary, directory = args.binary.resolve(strict=True), args.directory.resolve(strict=True)
    options = ["--search-vectors", args.search_vectors] if args.search_vectors else []
    started = datetime.now(timezone.utc)
    with ExitStack() as stack:
        cli = start_daemon(stack, str(binary), directory / "home", os.environ, *options)
        port = int(cli[2])
        assert port not in RESERVED_PORTS, port
        print(json.dumps({"port": port, **seed(Admin(cli), cli, directory, started, args.timeline_days)}), flush=True)
        # The suite closes stdin when it finishes with the daemon.
        sys.stdin.read()
