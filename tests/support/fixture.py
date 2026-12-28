"""Seed the same disposable workspace for terminal, browser and protocol checks."""
import base64
from support.harness import Mcp, invoke
from support.search import until


def seed(cli, directory):
    active, empty, unregistered = [directory / name for name in ("proj-active", "proj-empty", "unregistered")]
    for project in (active, empty, unregistered):
        project.mkdir()
    for project in (active, empty):
        invoke(cli, project, "project", "add")
    mcp = Mcp(cli)

    def add(kind, title, desc, **fields):
        return mcp.add_task(active, title, desc, kind=kind, **fields)

    root = add("task", "Release the synchronisation engine", "Prepare the next release.")
    phase = add("milestone", "Verify multi-writer editing", "Compare the three-way merge results.", parent=root)
    blocked = add("sub_task", "Preserve both writers’ edits", "Verify the merge under concurrent writes.",
                  parent=phase, status="blocked", next="Compare both saved revisions.", assignee="Release engineer")
    progress = add("sub_task", "Verify 日本語 and emoji 🔎", "Read and search mixed-script text.",
                   parent=phase, status="in-progress")
    decisions = [
        add("decision", "Which merge strategy should ship?", "Choose the default.", parent=blocked,
            options=["Three-way merge", "Ask the owner"]),
        add("decision", "What is the latency target?", "Explain the performance requirement.",
            parent=progress),
        add("decision", "Which report should we publish?", "Compare equal option labels.",
            parent=root, options=["First report", "Revised report", "Revised report"]),
    ]
    for task, text in [(root, "Retain the release notes."), (blocked, "Review the merge evidence.")]:
        mcp.call("task_note", active, task=task, text=text, author={"kind": "owner"})
    for number in range(1, 41):
        mcp.call("task_log", active, task=root, text=f"Verified merge scenario {number}.", author={"kind": "owner"})
    for task, filename, content in [(root, "release-notes.md", "The release includes three-way merge.\n"),
                                    (blocked, "writer-notes.txt", "Merge evidence for both writers.\n")]:
        mcp.call("artifact_add", active, author={"kind":"owner"}, task=task, name=filename, filename=filename,
                 bytes_base64=base64.b64encode(content.encode()).decode())
    until(lambda: mcp.call("search_query", active, text="merge", mode="exact")["items"],
          lambda hits: any(hit.get("task") == phase for hit in hits),
          "Search did not index the milestone description", timeout=15, interval=.05)
    return {"project": str(active), "empty": str(empty), "unregistered": str(unregistered), "root": root,
            "phase": phase, "blocked": blocked, "progress": progress, "decisions": decisions}
