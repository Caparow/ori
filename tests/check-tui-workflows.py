"""Verify task actions, read-only flows and file copies in a real terminal."""
from contextlib import ExitStack
from pathlib import Path
from hashlib import sha256
import json
import re
from support import terminal as tui
from support import terminal_colors as colors
import sys
import tempfile
from support.harness import invoke
from support.rpc import post




def inspect(terminal, project, title, task=None):
    terminal.launch(project=project)
    terminal.wait_row("Open  All  Archived", footer="/")
    if task is not None:
        terminal.filter_tasks(task)
        terminal.wait_row(f"· {task}", "X clear")
        terminal.wait_row(task, title[:20], "▌")
        terminal.keys("Enter")
    else:
        terminal.open_row(title)
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")


def inspector(terminal, admin, project, first, peer):
    inspect(terminal, project, "Inspect release")
    terminal.wait("Subtasks")
    terminal.open_row("Verify transport")
    terminal.wait("Transport checks")
    terminal.keys("a", "l")
    terminal.wait(f"Link {first} to another task")
    terminal.keys("Right")
    terminal.wait("‹ Blocked by ›")
    terminal.keys("Tab")
    terminal.type(peer)
    terminal.wait_row(peer, "Peer inspection")
    terminal.keys("C-s")
    terminal.wait("Link added.")
    terminal.wait(f"{peer} · Blocked by")
    terminal.open_row("Peer inspection")
    terminal.wait("Review peer evidence")
    listed, = admin.call("task_links", project=project, task=first)["items"]
    assert listed["edge"] == {"source": peer, "target": first, "relation": "block"}
    assert listed["peer"]["id"] == peer
    terminal.wait(f"{first} · Blocks")
    terminal.keys("Home")
    terminal.wait_row("▌", f"{first} · Blocks")
    terminal.wait_row("▌", "Verify transport")
    terminal.keys("u")
    terminal.wait("Remove this link?")
    terminal.keys("Enter")
    terminal.wait("Removed the link")
    terminal.gone(f"{first} · Blocks")
    assert admin.call("task_links", project=project, task=peer)["items"] == []
    terminal.click("Log")
    terminal.wait("Transport transcript begins")
    terminal.keys("L")
    terminal.wait("Append log entry")
    terminal.type("Approved transport Ω")
    terminal.keys("C-s")
    terminal.wait("Log entry appended.")
    terminal.wait("Approved transport Ω")
    terminal.keys("Tab")
    terminal.wait("Branch activity · logs hidden")
    terminal.click("logs hidden")
    terminal.wait("logs on")
    terminal.wait("Approved transport Ω")
    logs = admin.call("timeline", project=project, task=peer, event=["log"])["items"]
    assert logs[0]["text"] == "Approved transport Ω"
    terminal.keys("Home","Down")
    terminal.wait("Transport transcript")
    terminal.keys("i")
    terminal.wait(logs[1]["event_id"])
    terminal.keys("i")
    terminal.gone(logs[1]["event_id"])
    terminal.keys("Enter")
    terminal.wait_row("Work", "Timeline")
    terminal.wait("Branch activity · logs hidden")
    terminal.keys("Escape")
    terminal.wait("logs on")
    terminal.keys("Home")
    terminal.wait("Approved transport Ω")
    inspect(terminal, project, "Peer inspection")
    terminal.keys("c")
    terminal.wait(f"Add note to {peer}")
    terminal.type("Retain the peer rationale")
    terminal.keys("C-s")
    terminal.wait("Note added.")
    terminal.wait("Retain the peer rationale")
    note = admin.call("task_show", project=project, task=peer)["notes"][-1]
    assert note["text"] == "Retain the peer rationale" and note["author"]["kind"] == "owner", note


def archive(terminal, admin, project, task, child):
    inspect(terminal, project, "Inspect release")
    terminal.keys("a")
    terminal.wait("Archive branch")
    terminal.keys("x")
    terminal.wait(f"Archive {task}")
    terminal.wait_row("Archived as")
    terminal.keys("Right")
    terminal.wait_row("‹ Cancelled ›")
    terminal.keys("Tab")
    terminal.type("Transport superseded")
    terminal.keys("C-s")
    terminal.wait(f"{task} archived as cancelled.")
    assert admin.call("task_show", project=project, task=task)["archived"]
    assert admin.call("task_show", project=project, task=child)["archived"]
    terminal.launch(project=project)
    terminal.wait("Peer inspection")
    terminal.keys("V")
    terminal.open_row("Inspect release")
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")
    terminal.keys("a")
    terminal.wait("Restore branch")
    terminal.keys("R")
    terminal.wait(f"Restore {task}")
    terminal.wait("Reason")
    terminal.type("Review reopened evidence")
    terminal.keys("C-s")
    terminal.wait(f"{task} restored.")
    assert not admin.call("task_show", project=project, task=task)["archived"]
    assert not admin.call("task_show", project=project, task=child)["archived"]
    terminal.launch(project=project)
    terminal.ready("Inspect release")
    terminal.wait("Peer inspection")
    terminal.filter_tasks("Transport checks")
    terminal.wait_row("· Transport checks", "X clear")
    terminal.wait_row(child, "Verify transport")
    terminal.keys("X")
    terminal.wait("Peer inspection")
    terminal.filter_tasks("Transport checks")
    terminal.wait_row("· Transport checks", "X clear")
    terminal.wait_row(child, "Verify transport")
    terminal.keys("f")
    terminal.wait("apply filters")
    terminal.keys("C-u", "C-s")
    terminal.wait("Peer inspection")


def event(admin, project, task, kind):
    rows = admin.call("task_history", project=project, task=task)["events"]
    return next(row for row in rows if row["type"] == kind)


def link_and_note(terminal, admin, fixture):
    project = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]
    root, peer = ids["root"], ids["closed_flow"]
    other = ids["paused"]
    admin.call("task_link", project=project, task=root, relation="relate",
               targets=[other], author=tui.OWNER)
    inspect(terminal, project, "Release the harbour beacon", root)
    tui.select_link(terminal, other)
    terminal.keys("u")
    confirmation = terminal.wait("Remove this link?")
    assert confirmation.splitlines()[-1].strip() == "Enter remove link · Esc keep · ? keys", confirmation
    terminal.keys("Enter")
    terminal.wait(f"Removed the link relates to {other} from {root}.")
    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.keys("a", "l")
    terminal.wait(f"Link {root} to another task")
    terminal.wait("‹ Blocks ›")
    terminal.keys("Right")
    terminal.wait("‹ Blocked by ›")
    terminal.keys("Tab")
    terminal.type(peer)
    terminal.wait_row(peer, "Test the fog signal")
    terminal.keys("C-s")
    terminal.wait("Link added.")
    links = admin.call("task_links", project=project, task=root)["items"]
    assert {"source": peer, "target": root, "relation": "block"} in [row["edge"] for row in links]
    linked = event(admin, project, root, "task_link")
    assert linked["type"] == "task_link"
    assert linked["link"] == {"source": peer, "target": root, "relation": "block"}

    tui.select_link(terminal, peer)
    terminal.keys("u")
    assert "Enter remove link · Esc keep · ? keys" in terminal.wait("Remove this link?")
    terminal.keys("Escape")
    terminal.gone("Remove this link?")
    terminal.keys("Escape")
    assert f"· {root}" in terminal.wait_row("· ", root)

    terminal.open_row("Release the harbour beacon")
    terminal.wait("Next step")
    tui.select_link(terminal, peer)
    terminal.keys("a")
    terminal.wait("Edit fields")
    terminal.keys("x")
    archive = terminal.wait(f"Archive {root}")
    assert "Remove this link?" not in archive and "Archived as" not in archive, archive
    assert "Archive is not available yet:" in archive, archive
    terminal.keys("Escape")
    terminal.gone(f"Archive {root}")
    tui.select_link(terminal, peer)
    terminal.keys("u")
    terminal.wait("Remove this link?")
    terminal.keys("Enter")
    terminal.wait(f"Removed the link blocked by {peer} from {root}.")
    assert not admin.call("task_links", project=project, task=root)["items"]
    unlinked = event(admin, project, root, "task_unlink")
    assert unlinked["type"] == "task_unlink"
    assert unlinked["link"] == linked["link"] and unlinked["id"] > linked["id"]

    inspect(terminal, project, "Calibrate the lens", ids["pass_child"])
    tui.select_link(terminal, ids["defect"])
    terminal.keys("a")
    terminal.wait("Edit fields")
    terminal.keys("x")
    disabled = terminal.wait("Only top-level tasks can be archived")
    assert "Remove this link?" not in disabled, disabled

    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.keys("a", "l")
    terminal.wait("Relation")
    terminal.keys("Left", "Tab")
    terminal.type(peer)
    terminal.keys("C-s")
    terminal.wait("Link added.")
    tui.select_link(terminal, peer)
    terminal.keys("a")
    terminal.wait("Edit fields")
    terminal.keys("u")
    terminal.wait(f"Remove a link from {root}")
    terminal.wait_row("Relates to", peer)
    terminal.keys("Enter")
    terminal.wait("Remove this link?")
    terminal.keys("Enter")
    terminal.wait(f"Removed the link relates to {peer} from {root}.")
    assert not admin.call("task_links", project=project, task=root)["items"]
    removed = event(admin, project, root, "task_unlink")
    assert removed["link"]["relation"] == "relate"
    assert {removed["link"]["source"], removed["link"]["target"]} == {root, peer}
    assert removed["id"] > unlinked["id"]

    terminal.keys("c")
    terminal.wait(f"Add note to {root}")
    terminal.paste("Retain the peer rationale")
    terminal.keys("C-s")
    terminal.wait("Note added.")
    task = admin.call("task_show", project=project, task=root)
    assert task["notes"][-1]["text"] == "Retain the peer rationale", task
    note = event(admin, project, root, "note")
    assert note["type"] == "note"
    assert note["note"]["text"] == "Retain the peer rationale" and note["revision"] == task["revision"]





def flows(terminal, admin, fixture):
    project = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]

    def flow(task):
        task_id = ids[task]
        title = admin.call("task_show", project=project, task=task_id)["title"]
        inspect(terminal, project, title, task_id)
        terminal.click("Flow")
        screen = terminal.wait("Read-only here. Agents run flows over MCP or the CLI.")
        tui.check_task_controls(screen)
        return screen

    root = flow("root")
    assert "3 of 8 rounds used, 1 in progress" in root, root
    assert "1 pass below this" in root, root
    assert "Flow timeline" in root and "round-1" in root, root
    waiting = flow("wait_child")
    assert ids["wait_key"] in waiting and "Harbour master confirms the characteristic." in waiting, waiting
    paused = flow("paused")
    assert "CHECKPOINT" in paused and "Pier sections 1-4 surveyed." in paused, paused
    closed = flow("closed_flow")
    assert "OUTCOME" in closed and "Fog signal tested and accepted." in closed, closed
    assert "Flow timeline" in closed, closed
    child = flow("pass_child")
    assert f'Budget shared with {ids["root"]}' in child, child
    assert "i info" in child and child.index("Budget shared") < child.index("Flow timeline"), child
    assert ids["open_pass"] in child and "Check the lens focus." in child, child
    assert f'o open {ids["root"]}' in child.splitlines()[-1], child
    terminal.keys("o")
    terminal.wait_row("TASK "+ids["root"], " · r")
    terminal.wait("3 of 8 rounds used, 1 in progress")


def artifacts(terminal, admin, fixture, directory):
    project = fixture["projects"]["BCN"]
    files = fixture["artifacts"]
    root = fixture["ids"]["BCN"]["root"]
    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.click("Files")
    screen = terminal.wait("Read-only here. Agents store and link files over MCP or the CLI.")
    tui.check_task_controls(screen)
    stored = files["stored"]
    for entry in (stored, files["url"], files["path"]):
        assert entry["name"] in screen, screen
    terminal.open_row(stored["name"])
    plain = terminal.wait("Revisions   2")
    assert "Stored file" in plain and "i info" in plain, plain
    tui.check_capture(plain, fixture, 120)
    current = admin.call("artifact_show", project=project, task=stored["task"], name=stored["name"])
    tui.check_file_detail(plain, current, 120)
    terminal.keys("i")
    terminal.wait("sha256:" + current["sha256"][:8])
    destination = directory / "verified.bin"
    terminal.keys("s")
    terminal.wait("Save to local path")
    terminal.type(str(destination))
    terminal.keys("C-s")
    terminal.wait("Copy saved.")
    tui.poll(destination.exists, terminal.screen)
    assert sha256(destination.read_bytes()).hexdigest() == current["sha256"]
    terminal.keys("Escape")
    terminal.wait("Read-only here. Agents store and link files over MCP or the CLI.")
    terminal.open_row(files["url"]["name"])
    screen = terminal.wait_row("Location", "https://example.test/charts/beacon", full_screen=True)
    assert "s save copy" not in screen, screen
    terminal.keys("Escape")
    terminal.wait("Read-only here. Agents store and link files over MCP or the CLI.")
    terminal.keys("Escape")
    terminal.wait(f"· {root}")
    terminal.keys("6")
    screen = terminal.wait(files["project"]["name"])
    assert any(all(tab in line for tab in ("Tasks", "Decisions", "Timeline", "Files"))
               for line in screen.splitlines()), screen
    terminal.keys("4")
    terminal.wait(f"· {root}")
    terminal.keys("6")
    terminal.wait(files["project"]["name"])
    terminal.open_row(files["project"]["name"])
    screen = terminal.wait_row("Owner", "project", full_screen=True)
    tui.check_task_controls(screen)


def log(terminal, admin, fixture):
    project = fixture["projects"]["BCN"]
    root = fixture["ids"]["BCN"]["root"]
    stored = fixture["artifacts"]["stored"]
    admin.call("task_log", project=project, task=root, text="Release checklist reviewed.", author=tui.OWNER)
    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.click("Log")
    previous = admin.call("timeline", project=project, task=root, event=["log"])["items"][0]["text"]
    terminal.wait(previous.splitlines()[0])
    terminal.wait("Log (1)")
    terminal.keys("L")
    terminal.wait("Append log entry")
    terminal.type("Verified fixture copy Ω")
    terminal.keys("Tab")
    terminal.type(stored["name"])
    terminal.keys("C-s")
    terminal.wait("Log entry appended.")
    terminal.wait("Verified fixture copy Ω")
    terminal.wait_row("Pinned file", stored["name"])
    entry = admin.call("timeline", project=project, task=root, event=["log"])["items"][0]
    assert entry["text"] == "Verified fixture copy Ω" and entry["artifact"]["name"] == stored["name"], entry
    assert event(admin, project, root, "log")["artifact"]["name"] == stored["name"]


def status_and_archive(terminal, admin, fixture):
    project = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]
    root, child = ids["root"], ids["pass_child"]
    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.keys("s")
    terminal.wait_row("Status", "was", "In progress")
    terminal.keys("Right", "Right", "Right")
    terminal.wait_row("Closed as", "Completed")
    terminal.keys("Tab", "Tab")
    terminal.type("Firmware released to all berths.")
    terminal.keys("Enter")
    refused = terminal.wait_row(f"Ori did not close {root}.", footer="Enter retry", full_screen=True)
    assert "Firmware released to all berths." in refused and "Closed as" in refused, refused
    assert "open decision" in refused, refused
    assert "Enter retry" in refused.splitlines()[-1], refused
    terminal.keys("BTab", "BTab", "i")
    terminal.wait_row("conflict")
    assert admin.call("task_show", project=project, task=root)["status"] == "in-progress"
    assert admin.call("flow_status", project=project, task=child)["open_passes"][0]["key"] == ids["open_pass"]

    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.keys("a")
    terminal.wait("Edit fields")
    terminal.keys("x")
    blocked = terminal.wait("Archive is not available yet:")
    assert "‹ Completed ›" not in blocked and "▌" not in blocked, blocked
    terminal.wait_row("A pass is still in progress.", ids["open_pass"], child)
    blocked = terminal.wait("Open flows in this branch:")
    assert "Ctrl+S" not in blocked.splitlines()[-1], blocked
    assert "Agents close flows over MCP or the CLI." in blocked, blocked

    archived = ids["archived"]
    prior = event(admin, project, archived, "archive")["previous_status"]
    terminal.launch(project=project)
    terminal.project_ready()
    terminal.keys("V")
    terminal.open_row("Retire the old foghorn")
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")
    terminal.keys("a")
    terminal.wait("Restore branch")
    terminal.keys("R")
    terminal.wait(f"Restore {archived}")
    terminal.wait_row("Archived as Completed", "It returns as Planned.")
    terminal.type("Restore for review.")
    terminal.keys("C-s")
    terminal.wait(f"{archived} restored.")
    task = admin.call("task_show", project=project, task=archived)
    assert not task["archived"] and task["status"] == prior, task
    restored = event(admin, project, archived, "reopen")
    assert restored["reason"] == "Restore for review." and restored["new_status"] == prior, restored


def create_and_edit(terminal, admin, fixture):
    project = fixture["projects"]["BCN"]
    terminal.launch(project=project)
    terminal.project_ready()
    terminal.keys("N")
    terminal.wait("‹ Task ›")
    terminal.keys("Tab")
    terminal.type("Check the spare reflector")
    terminal.keys("Tab")
    terminal.paste("Inspect the reflector and record the condition.")
    terminal.keys("C-s")
    created = terminal.wait("Created ")
    root = re.search(r"Created (BCN-T-\d+)\.", created).group(1)
    original = admin.call("task_show", project=project, task=root)
    assert original["title"] == "Check the spare reflector"
    assert original["desc"] == "Inspect the reflector and record the condition." and original["status"] == "planned"
    assert event(admin, project, root, "created")["title"] == original["title"]

    terminal.wait(original["desc"])
    terminal.keys("n")
    terminal.wait_row("Under", root, original["title"])
    terminal.wait("‹ Subtask ›")
    terminal.keys("Tab")
    terminal.type("Inspect bracket")
    terminal.keys("Tab")
    terminal.type("Inspect the spare mounting bracket.")
    terminal.keys("C-s")
    created = terminal.wait("Created BCN-S-")
    child = re.search(r"Created (BCN-S-\d+)\.", created).group(1)
    saved = admin.call("task_show", project=project, task=child)
    assert saved["parent"] == root
    assert saved["title"] == "Inspect bracket"
    assert saved["desc"] == "Inspect the spare mounting bracket."
    assert event(admin, project, child, "created")["parent"] == root

    inspect(terminal, project, original["title"], root)
    terminal.keys("s")
    terminal.wait_row("Status", "was", "Planned")
    terminal.keys("Right", "Right", "Tab")
    terminal.type("Waiting for a bracket.")
    terminal.keys("Enter")
    terminal.wait(f"{root} is now Blocked.")
    assert admin.call("task_show", project=project, task=root)["status"] == "blocked"
    assert event(admin, project, root, "updated")["new_status"] == "blocked"

    actor = {"kind": "agent", "agent": "tide-planner", "session": "tui-test"}
    def edit(title):
        terminal.keys("e")
        terminal.wait(f"Edit {root}")
        terminal.wait("Task · set when the task was created")
        terminal.wait("More fields")
        terminal.keys("C-u")
        terminal.type(title)
        terminal.wait(title)

    terminal.keys("e")
    terminal.wait(f"Edit {root}")
    admin.call("task_update", project=project, task=root, title="Reflector surveyed at dawn", author=actor)
    refreshed = terminal.wait("Reflector surveyed at dawn")
    assert "Your draft is kept" not in refreshed, refreshed
    terminal.keys("C-u")
    terminal.type("Reflector inspection")
    terminal.wait("Reflector inspection")
    admin.call("task_update", project=project, task=root, next="Bring the spare bracket.", author=actor)
    terminal.wait("tide-planner changed this task. Your draft is kept.")
    terminal.keys("C-s")
    terminal.wait("Changes saved.")
    saved = admin.call("task_show", project=project, task=root)
    assert saved["title"] == "Reflector inspection" and saved["next"] == "Bring the spare bracket.", saved
    assert event(admin, project, root, "updated")["patch"]["title"] == saved["title"]

    for overwrite, draft in ((True, "Owner draft"), (False, "Revised owner draft")):
        edit(draft)
        agent_title = f"Agent edit {overwrite}"
        admin.call("task_update", project=project, task=root, title=agent_title, author=actor)
        terminal.wait("Your draft is kept.")
        terminal.keys("C-s")
        pane = terminal.wait("tide-planner changed this task while you were editing.")
        assert "Field" in pane and "Yours" in pane and "Now saved" in pane, pane
        terminal.wait_row("Title", draft, agent_title)
        terminal.keys("C-o" if overwrite else "C-r")
        if overwrite:
            terminal.wait("Saved over the newer version. Both versions are in history.")
            assert admin.call("task_show", project=project, task=root)["title"] == draft
            assert event(admin, project, root, "updated")["patch"]["title"] == draft
        else:
            terminal.wait("Loaded the saved version. Your draft was discarded.")
            pane = terminal.wait(agent_title)
            assert draft not in pane, pane
            assert admin.call("task_show", project=project, task=root)["title"] == agent_title
            terminal.keys("Escape")

    terminal.keys("a")
    terminal.wait("Edit fields")
    terminal.keys("x")
    terminal.wait(f"Archive {root} and its 1 descendant")
    terminal.keys("Right", "Tab")
    terminal.type("Replaced by a new reflector.")
    terminal.keys("C-s")
    terminal.wait(f"{root} archived as cancelled.")
    for task in (root, child):
        assert admin.call("task_show", project=project, task=task)["archived"]
    archived = event(admin, project, root, "archive")
    assert archived["disposition"] == "cancelled" and archived["previous_status"] == "blocked", archived


def move(terminal, admin, fixture):
    project, destination = (fixture["projects"][key] for key in ("BCN", "ATL"))
    ids = fixture["ids"]["BCN"]
    branch = ids["milestone"]
    child = ids["pass_child"]
    # The fixture starts with a reserved pass and a link crossing this subtree.
    admin.call("flow_pass_finish", project=project, task=child, key=ids["open_pass"],
               outcome="Lens focus verified.", author=tui.OWNER)
    admin.call("task_unlink", project=project, task=ids["defect"], relation="block",
               targets=[child], author=tui.OWNER)
    inspect(terminal, project, "Commission the lantern", branch)
    terminal.keys("m")
    terminal.wait(f"Move {branch} and its")
    def project_choice():
        return next((row for row in terminal.screen().splitlines() if "‹" in row), None)

    previous = tui.poll(project_choice, terminal.screen)
    for _ in fixture["projects"]:
        terminal.keys("Right")
        previous = tui.poll(lambda: row if (row := project_choice()) and row != previous else None,
                               terminal.screen)
        if f"‹ {Path(destination).name} ›" in previous:
            break
    else:
        raise AssertionError(previous)
    terminal.wait("Moving to another project gives")
    terminal.keys("Tab")
    atl_root = fixture["ids"]["ATL"]["root"]
    terminal.type("Chart the approach")
    terminal.wait_row(atl_root, "Chart the approach channel")
    terminal.keys("Enter")
    terminal.wait_row(atl_root + "▏")
    terminal.keys("C-s")
    terminal.wait("IDs changed because the task left")
    result = terminal.wait_row(branch, "→", "Commission the lantern", full_screen=True)
    mapping = next(row for row in result.splitlines() if branch in row and "→" in row)
    new_id = re.search(r"→ (ATL-M-\d+)", mapping).group(1)
    assert "Enter open " + new_id in result.splitlines()[-1]
    status, body = post(f"http://127.0.0.1:{terminal.port}", "TaskService/taskShow",
                        {"project": project, "task": branch})
    assert status == 404 and body["code"] == "not_found", (status, body)
    moved = admin.call("task_show", project=destination, task=new_id)
    assert moved["title"] == "Commission the lantern" and moved["parent"] == atl_root, moved
    assert event(admin, destination, new_id, "move")["source_id"] == branch
    terminal.keys("Enter")
    terminal.wait_row("TASK "+new_id, " · r")
    terminal.wait("Milestone")


def tags(terminal, admin, cli, directory):
    project = directory / "Tagging"
    project.mkdir()
    invoke(cli, project, "project", "add")
    project = str(project)
    owner = tui.OWNER
    root = admin.add(project, "task", "Beacon tagging", owner)
    wire = admin.add(project, "sub_task", "Wire the sensor", owner, parent=root, tags=["api", "auth"])
    paint = admin.add(project, "sub_task", "Paint the sensor", owner, parent=root, tags=["api"])
    crate = admin.add(project, "task", "Store the sensor crate", owner, tags=["docs"])
    rail = tui.rail_columns(terminal.size[0])

    def shown(task):
        return json.loads(invoke(cli, project, "task", "show", task, "--json"))

    def task_count():
        return len(admin.call("task_list", project=project, view="all")["items"])

    def preview(title, value):
        terminal.launch(project=project)
        terminal.wait(title)
        terminal.select_row(lambda row: title in row, task_count())

        def matches(screen):
            context = [line[-rail:] for line in screen.splitlines()]
            if not any(title in line for line in context):
                return False
            facts = [line.strip(" │") for line in context if line.strip(" │").startswith("tags ")]
            return facts == ([] if value is None else [f"tags        {value}"])

        screen = terminal.frame(matches, f"Preview of {title!r} does not show tags {value!r}")
        assert not any("#" in line[:-rail] for line in screen.splitlines()[2:-1]), screen

    def inspected(value):
        def matches(screen):
            if "Edit " in screen or "History" not in screen:
                return False
            rows = [line.split() for line in screen.splitlines() if line.lstrip().startswith("Tags ")]
            return rows == ([] if value is None else [["Tags", *value.split()]])

        terminal.frame(matches, f"Inspector does not show tags {value!r}")

    def new_task(title, value):
        terminal.launch(project=project)
        terminal.wait("Beacon tagging")
        terminal.keys("N")
        terminal.wait("‹ Task ›")
        terminal.keys("Tab")
        terminal.type(title)
        terminal.keys("Tab", "Tab", "Tab")
        terminal.type(value)
        terminal.wait_row(value.strip(), "▌")
        terminal.keys("C-s")

    def edit(task, value):
        terminal.keys("e")
        terminal.wait(f"Edit {task}")
        terminal.keys("Tab", "Tab", "Tab", "Tab", "C-u")
        if value:
            terminal.type(value)
            terminal.wait_row(value, "▌")
        terminal.keys("C-s")

    def discard():
        terminal.keys("Escape")
        terminal.wait("Discard changes?")
        terminal.keys("Enter")
        terminal.gone("Discard changes?")

    # Refused drafts stay in the form and write nothing.
    many = ",".join(f"t{number:02}" for number in range(17))
    for value, error in (("au#th", "Invalid task tag."), ("a" * 49, "Invalid task tag."),
                         (many, "a task can have at most 16 tags")):
        before = task_count()
        new_task("Refused draft", value)
        screen = terminal.wait(error)
        assert "New task in" in screen and "Refused draft" in screen, screen
        assert "invalid_argument" not in screen, screen
        assert any("▌" in line and value[:40] in line for line in screen.splitlines()), screen
        assert task_count() == before
        discard()

    new_task("Label the housing", "  V2 ,  Auth,API , api ")
    created = terminal.wait("Created ")
    label = re.search(r"Created (\S+-T-\d+)\.", created).group(1)
    assert shown(label)["tags"] == ["api", "auth", "v2"]
    inspected("#api #auth #v2")
    preview("Label the housing", "#api #auth #v2")

    inspect(terminal, project, "Label the housing", label)
    inspected("#api #auth #v2")
    revision = shown(label)["revision"]
    edit(label, "api, b@d")
    screen = terminal.wait("Invalid task tag.")
    assert f"Edit {label}" in screen, screen
    terminal.wait_row("api, b@d", "▌")
    assert shown(label)["revision"] == revision and shown(label)["tags"] == ["api", "auth", "v2"]
    discard()

    edit(label, "api, v2, Web")
    inspected("#api #v2 #web")
    assert shown(label)["tags"] == ["api", "v2", "web"]
    edit(label, "")
    inspected(None)
    assert shown(label)["tags"] == []
    preview("Label the housing", None)
    preview("Wire the sensor", "#api #auth")

    terminal.launch(project=project)
    terminal.wait("Label the housing")
    terminal.keys("3")
    def wait_event(action, *, selected=False):
        row = tui.timeline_row("You", action, label)
        terminal.frame(lambda s: any(row.search(line) and (not selected or "▌" in line)
                                     for line in s.splitlines()), f"Missing {action} {label}")

    updated = "updated tags (+#web, -#auth) on"
    wait_event("removed tags #api, #v2, #web from", selected=True)
    wait_event(updated)
    terminal.keys("i")
    screen = terminal.wait_row("Tags removed", "#api #v2 #web", full_screen=True)
    assert "Tags added" not in screen, screen
    terminal.keys("i")
    terminal.gone("Tags removed")
    terminal.keys("Down")
    wait_event(updated, selected=True)
    terminal.keys("i")
    screen = terminal.wait_row("Tags added", "#web", full_screen=True)
    assert any(line.split()[:4] == ["▌", "Tags", "removed", "#auth"] for line in screen.splitlines()), screen
    terminal.keys("i")

    def title_styles(ansi, title):
        for row in colors.cells(ansi):
            line = "".join(glyph for glyph, _ in row)
            if title in line[:-rail]:
                start = line.index(title)
                return [style["dim"] for _, style in row[start:start + len(title)]]
        raise AssertionError(title)

    def filtered(value, label_text, matches, hidden):
        terminal.keys("f")
        terminal.wait("apply filters")
        terminal.keys("Tab", "C-u")
        terminal.type(value)
        terminal.keys("C-s")
        summary = f"{len(matches)} match, ancestors dimmed"
        screen = terminal.ready(summary, plain=True, loaded=lambda s: label_text in s.splitlines()[1] and "apply filters" not in s)
        listed = [line[:-rail] for line in screen.splitlines()[2:-1]]
        for title in ("Beacon tagging", *matches):
            assert any(title in line for line in listed), (title, screen)
        for title in hidden:
            assert not any(title in line for line in listed), (title, screen)

    terminal.launch(project=project)
    terminal.wait("Label the housing")
    filtered("#API", "· tag:api  X clear", ("Wire the sensor", "Paint the sensor"),
             ("Store the sensor crate", "Label the housing"))
    filtered("auth, api", "· tags:api,auth  X clear", ("Wire the sensor",),
             ("Paint the sensor", "Store the sensor crate", "Label the housing"))
    terminal.keys("Home", "Down")
    terminal.wait_row("▌", "Wire the sensor")
    ansi = terminal.ready("ancestors dimmed", plain=False)
    assert all(title_styles(ansi, "Beacon tagging")), "Ancestor is not dimmed"
    assert not any(title_styles(ansi, "Wire the sensor")), "Match is dimmed"
    terminal.keys("X")
    for title in ("Paint the sensor", "Store the sensor crate", "Label the housing"):
        terminal.wait(title)
    assert "tag" not in terminal.screen().splitlines()[1]

    def results(facet, hits, query="sensor"):
        def matches(screen):
            bounds = terminal.modal_bounds(screen, "Search")
            if bounds is None:
                return False
            x, top, right, bottom = bounds
            body = [line[x + 1:right] for line in screen.splitlines()[top + 1:bottom]]
            found = {task for task in (root, wire, paint, crate, label)
                     if any(re.search(rf"(?<!\S)▌?{task} ", line.lstrip()) for line in body)}
            return (any(f"/ {query}" in line for line in body) and any(line.rstrip().endswith(facet) for line in body)
                    and found == set(hits) and any(f"({len(hits)})" in line for line in body))

        return terminal.frame(matches, f"Search does not show {facet!r} with {hits}")

    terminal.keys("/")
    terminal.wait("Best match")
    terminal.type("sensor")
    results("Tag: Any", (wire, paint, crate))
    terminal.keys("BTab", "Space")
    terminal.wait("Esc leave")
    terminal.keys("Space")
    results("Tag: #api ✓ (1)", (wire, paint))
    terminal.keys("Right", "Space")
    results("Tag: #auth ✓ (2)", (wire,))
    terminal.keys("Escape")
    results("Tag: #api, #auth", (wire,))
    terminal.keys("C-r")
    results("Tag: Any", (wire, paint, crate))
    terminal.keys("C-u")
    terminal.type("auth")
    terminal.wait_row("Tags", "#api #auth")
    terminal.keys("Escape")
    terminal.gone("┌ Search")


def verify(binary, directory, stack):
    cli, admin, fixture = tui.seed(binary, directory, stack)
    terminal = tui.Terminal(stack, directory, binary, cli[2])
    flows(terminal, admin, fixture)
    artifacts(terminal, admin, fixture, directory)
    log(terminal, admin, fixture)
    link_and_note(terminal, admin, fixture)
    status_and_archive(terminal, admin, fixture)
    create_and_edit(terminal, admin, fixture)
    move(terminal, admin, fixture)
    project = directory / "Release"
    project.mkdir()
    invoke(cli, project, "project", "add")
    project = str(project)
    task = admin.add(project, "task", "Inspect release", tui.OWNER, desc="Release evidence")
    first = admin.add(project, "sub_task", "Verify transport", tui.OWNER,
                      desc="Transport checks", parent=task)
    peer = admin.add(project, "task", "Peer inspection", tui.OWNER, desc="Review peer evidence")
    admin.call("task_log", project=project, task=peer,
               text="Transport transcript begins. " + "Observation. " * 1200, author=tui.OWNER)
    inspector(terminal, admin, project, first, peer)
    archive(terminal, admin, project, task, first)
    tags(terminal, admin, cli, directory)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-workflows-") as temp, ExitStack() as stack:
        verify(str(Path(sys.argv[1]).resolve(strict=True)), Path(temp).resolve(), stack)
    print("Terminal task writes, tags, read-only flows and file copies passed.")
