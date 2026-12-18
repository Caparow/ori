"""Verify task actions, read-only flows and file copies in a real terminal."""
from contextlib import ExitStack
from pathlib import Path
from hashlib import sha256
import json
import re
import runpy
import sys
import tempfile


tests = Path(__file__).resolve().parent
tui = runpy.run_path(str(tests / "check-tui.py"))
support = runpy.run_path(str(tests / "check-decisions.py"))


def inspect(terminal, project, title, task=None):
    terminal.launch(project=project)
    terminal.wait_row("Open", "All", "Archived", "f filter", footer=" shown · ")
    if task is not None:
        terminal.keys("f")
        terminal.wait("Filter ▏")
        terminal.type(task)
        terminal.keys("Enter")
        terminal.wait_row(f"Filter {task}", "x clear")
        terminal.wait_row(task, title)
    terminal.click(title)
    terminal.wait_row("Work", "Decisions", "Files", "Timeline")


def inspector(terminal, admin, project, first, peer):
    inspect(terminal, project, "Inspect release")
    terminal.wait("Subtasks")
    terminal.click("Verify transport")
    terminal.wait("Transport checks")
    terminal.keys("k")
    terminal.wait(f"Link {first} to another task")
    terminal.keys("Right")
    terminal.wait("‹ Blocked by ›")
    terminal.keys("Tab")
    terminal.type(peer)
    terminal.wait_row(peer, "Peer inspection")
    terminal.keys("C-s")
    terminal.wait("Link added.")
    terminal.wait("Blocked by " + peer)
    terminal.click("Blocked by " + peer)
    terminal.wait("Review peer evidence")
    assert admin.call("task_links", project=project, task=first)["items"] == [
        {"source": peer, "target": first, "relation": "block"}
    ]
    terminal.wait("Blocks " + first)
    terminal.keys("Home")
    terminal.wait_row("▌", "Blocks " + first)
    terminal.keys("x")
    terminal.wait("Remove this link?")
    terminal.keys("Enter")
    terminal.wait("Removed the link")
    terminal.gone("Blocks " + first)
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
    terminal.wait("Transport transcript begins")
    terminal.keys("Home")
    terminal.keys("Down")
    terminal.keys("i")
    terminal.wait(logs[1]["event_id"])
    terminal.keys("i")
    terminal.gone(logs[1]["event_id"])
    terminal.keys("Enter")
    terminal.wait_row("Work", "Timeline")
    terminal.wait("Branch activity · logs hidden")
    terminal.keys("Escape")
    terminal.wait("logs on")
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
    terminal.keys("X")
    terminal.click("Inspect release")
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
    terminal.keys("f")
    terminal.wait("Filter ▏")
    terminal.type("Transport checks")
    terminal.keys("Enter")
    terminal.wait_row("Filter Transport checks", "x clear")
    terminal.wait_row(child, "Verify transport")
    terminal.keys("x")
    terminal.wait("Peer inspection")
    terminal.keys("f")
    terminal.wait("Filter ▏")
    terminal.type("Transport checks")
    terminal.keys("Enter")
    terminal.wait_row("Filter Transport checks", "x clear")
    terminal.wait_row(child, "Verify transport")
    terminal.keys("f")
    terminal.wait("Filter Transport checks▏")
    terminal.keys("C-u", "Enter")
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
               targets=[other], author=tui["OWNER"])
    inspect(terminal, project, "Release the harbour beacon", root)
    tui["select_link"](terminal, other)
    terminal.keys("x")
    confirmation = terminal.wait("Remove this link?")
    assert confirmation.splitlines()[-1].strip() == "enter remove link · esc keep · ? keys", confirmation
    terminal.keys("Enter")
    terminal.wait(f"Removed the link relates to {other} from {root}.")
    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.keys("k")
    terminal.wait(f"Link {root} to another task")
    terminal.wait("‹ Blocks ›")
    terminal.keys("Right")
    terminal.wait("‹ Blocked by ›")
    terminal.keys("Tab")
    terminal.type(peer)
    terminal.wait_row(peer, "Test the fog signal")
    terminal.keys("C-s")
    terminal.wait("Link added.")
    assert {"source": peer, "target": root, "relation": "block"} in admin.call(
        "task_links", project=project, task=root)["items"]
    assert event(admin, project, root, "task_link")["type"] == "task_link"

    tui["select_link"](terminal, peer)
    terminal.keys("x")
    assert "enter remove link · esc keep · ? keys" in terminal.wait("Remove this link?")
    terminal.keys("Escape")
    terminal.gone("Remove this link?")
    terminal.keys("Escape")
    assert f"Filter {root}" in terminal.wait_row("Filter ", root)

    terminal.click("Release the harbour beacon")
    terminal.wait("Next step")
    tui["select_link"](terminal, peer)
    terminal.keys("a")
    terminal.wait("Edit fields")
    terminal.keys("x")
    archive = terminal.wait(f"Archive {root}")
    assert "Remove this link?" not in archive and "Archived as" not in archive, archive
    assert "Archive is not available yet:" in archive, archive
    terminal.keys("Escape")
    tui["select_link"](terminal, peer)
    terminal.keys("x")
    terminal.wait("Remove this link?")
    terminal.keys("Enter")
    terminal.wait(f"Removed the link blocked by {peer} from {root}.")
    assert not admin.call("task_links", project=project, task=root)["items"]
    assert event(admin, project, root, "task_unlink")["type"] == "task_unlink"

    inspect(terminal, project, "Calibrate the lens", ids["pass_child"])
    tui["select_link"](terminal, ids["defect"])
    terminal.keys("a")
    terminal.wait("Edit fields")
    terminal.keys("x")
    disabled = terminal.wait("Only top-level tasks can be archived")
    assert "Remove this link?" not in disabled, disabled

    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.keys("k")
    terminal.wait("Relation")
    terminal.keys("Left", "Tab")
    terminal.type(peer)
    terminal.keys("C-s")
    terminal.wait("Link added.")
    tui["select_link"](terminal, peer)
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
    assert event(admin, project, root, "task_unlink")["link"]["relation"] == "relate"

    terminal.keys("c")
    terminal.wait(f"Add note to {root}")
    terminal.paste("Retain the peer rationale")
    terminal.keys("C-s")
    terminal.wait("Note added.")
    task = admin.call("task_show", project=project, task=root)
    assert task["notes"][-1]["text"] == "Retain the peer rationale", task
    assert event(admin, project, root, "note")["type"] == "note"





def flows(terminal, admin, fixture):
    project = fixture["projects"]["BCN"]
    ids = fixture["ids"]["BCN"]

    def flow(task):
        task_id = ids[task]
        title = admin.call("task_show", project=project, task=task_id)["title"]
        inspect(terminal, project, title, task_id)
        terminal.click("Flow")
        screen = terminal.wait("Read-only here. Agents run flows over MCP or the CLI.")
        tui["check_task_controls"](screen)
        return screen

    root = flow("root")
    assert "3 of 8 rounds used, 1 in progress" in root, root
    assert "1 pass below this task counts against the budget." in root, root
    assert "Finished passes  newest first" in root and "round-3" in root, root
    waiting = flow("wait_child")
    assert ids["wait_key"] in waiting and "Harbour master confirms the characteristic." in waiting, waiting
    paused = flow("paused")
    assert "Handoff" in paused and "Pier sections 1-4 surveyed." in paused, paused
    closed = flow("closed_flow")
    assert "Outcome" in closed and "Fog signal tested and accepted." in closed, closed
    assert "Finished passes" in closed, closed
    child = flow("pass_child")
    assert f'Passes here count against the budget of {ids["root"]}.' in child, child
    assert "↑↓ scroll" in child and child.index("Passes here count") < child.index("Passes in progress"), child
    assert ids["open_pass"] in child and "Check the lens focus." in child, child
    assert f'o open {ids["root"]}' in child.splitlines()[-1], child
    terminal.keys("o")
    terminal.wait_row(ids["root"], "Task")
    terminal.wait("3 of 8 rounds used, 1 in progress")


def artifacts(terminal, admin, fixture, directory):
    project = fixture["projects"]["BCN"]
    files = fixture["artifacts"]
    root = fixture["ids"]["BCN"]["root"]
    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.click("Files")
    screen = terminal.wait("Read-only here. Agents store and link files over MCP or the CLI.")
    tui["check_task_controls"](screen)
    stored = files["stored"]
    for entry in (stored, files["url"], files["path"]):
        assert entry["name"] in screen, screen
    terminal.click(stored["name"])
    plain = terminal.wait("Revisions   2")
    assert "Stored file" in plain and "i details" in plain, plain
    tui["check_capture"](plain, fixture, 120)
    terminal.keys("i")
    current = admin.call("artifact_show", project=project, task=stored["task"], name=stored["name"])
    terminal.wait(current["sha256"][:12] + "…")
    destination = directory / "verified.bin"
    terminal.keys("s")
    terminal.wait("Save to local path")
    terminal.type(str(destination))
    terminal.keys("C-s")
    terminal.wait("Copy saved.")
    tui["poll"](destination.exists, terminal.screen)
    assert sha256(destination.read_bytes()).hexdigest() == current["sha256"]
    terminal.keys("Escape")
    terminal.wait("Read-only here. Agents store and link files over MCP or the CLI.")
    terminal.click(files["url"]["name"])
    screen = terminal.wait_row("Location", "https://example.test/charts/beacon", full_screen=True)
    assert "s save a copy" not in screen, screen
    terminal.keys("Escape")
    terminal.wait("Read-only here. Agents store and link files over MCP or the CLI.")
    terminal.keys("Escape")
    terminal.wait(f"Filter {root}")
    terminal.keys("A")
    screen = terminal.wait(files["project"]["name"])
    assert any(all(tab in line for tab in ("Tasks", "Decisions", "Timeline", "Files"))
               for line in screen.splitlines()), screen
    terminal.keys("Tab")
    terminal.wait(f"Filter {root}")
    terminal.keys("A")
    terminal.wait(files["project"]["name"])
    terminal.click(files["project"]["name"])
    screen = terminal.wait_row("Owner", "project", full_screen=True)
    tui["check_task_controls"](screen)


def log(terminal, admin, fixture):
    project = fixture["projects"]["BCN"]
    root = fixture["ids"]["BCN"]["root"]
    stored = fixture["artifacts"]["stored"]
    admin.call("task_log", project=project, task=root, text="Release checklist reviewed.", author=tui["OWNER"])
    inspect(terminal, project, "Release the harbour beacon", root)
    terminal.click("Log")
    previous = admin.call("timeline", project=project, task=root, event=["log"])["items"][0]["text"]
    terminal.wait(previous.splitlines()[0])
    terminal.wait("Log 1")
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
    refused = terminal.wait_row(f"Ori did not close {root}.", footer="enter retry", full_screen=True)
    assert "Firmware released to all berths." in refused and "Closed as" in refused, refused
    assert "open decision" in refused, refused
    assert "enter retry" in refused.splitlines()[-1], refused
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
    assert "ctrl-s" not in blocked.splitlines()[-1], blocked
    assert "Agents close flows over MCP or the CLI." in blocked, blocked

    archived = ids["archived"]
    prior = event(admin, project, archived, "archive")["previous_status"]
    terminal.launch(project=project)
    terminal.project_ready()
    terminal.keys("X")
    terminal.click("Retire the old foghorn")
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
    assert admin.call("task_show", project=project, task=child)["parent"] == root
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
               outcome="Lens focus verified.", author=tui["OWNER"])
    admin.call("task_unlink", project=project, task=ids["defect"], relation="block",
               targets=[child], author=tui["OWNER"])
    inspect(terminal, project, "Commission the lantern", branch)
    terminal.keys("m")
    terminal.wait(f"Move {branch} and its")
    def project_choice():
        return next((row for row in terminal.screen().splitlines() if "‹" in row), None)

    previous = tui["poll"](project_choice, terminal.screen)
    for _ in fixture["projects"]:
        terminal.keys("Right")
        previous = tui["poll"](lambda: row if (row := project_choice()) and row != previous else None,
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
    assert "enter open " + new_id in result.splitlines()[-1]
    try:
        admin.call("task_show", project=project, task=branch)
    except AssertionError as error:
        _, _, status, body = error.args[0]
        assert status == 404 and json.loads(body)["code"] == "not_found", error
    else:
        raise AssertionError(f"{branch} still resolves in the source project")
    moved = admin.call("task_show", project=destination, task=new_id)
    assert moved["title"] == "Commission the lantern" and moved["parent"] == atl_root, moved
    assert event(admin, destination, new_id, "move")["source_id"] == branch
    terminal.keys("Enter")
    terminal.wait_row(new_id, "Milestone")


def verify(binary, directory, stack):
    cli, admin, fixture = tui["seed"](binary, directory, stack)
    terminal = tui["Terminal"](stack, directory, binary, cli[2])
    flows(terminal, admin, fixture)
    artifacts(terminal, admin, fixture, directory)
    log(terminal, admin, fixture)
    link_and_note(terminal, admin, fixture)
    status_and_archive(terminal, admin, fixture)
    create_and_edit(terminal, admin, fixture)
    move(terminal, admin, fixture)
    project = directory / "Release"
    project.mkdir()
    support["invoke"](cli, project, "project", "add")
    project = str(project)
    task = admin.add(project, "task", "Inspect release", tui["OWNER"], desc="Release evidence")
    first = admin.add(project, "sub_task", "Verify transport", tui["OWNER"],
                      desc="Transport checks", parent=task)
    peer = admin.add(project, "task", "Peer inspection", tui["OWNER"], desc="Review peer evidence")
    admin.call("task_log", project=project, task=peer,
               text="Transport transcript begins. " + "Observation. " * 1200, author=tui["OWNER"])
    inspector(terminal, admin, project, first, peer)
    archive(terminal, admin, project, task, first)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-workflows-") as temp, ExitStack() as stack:
        verify(str(Path(sys.argv[1]).resolve(strict=True)), Path(temp).resolve(), stack)
    print("Terminal task writes, read-only flows and file copies passed.")
