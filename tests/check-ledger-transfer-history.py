"""Verify imported and native history, immutable evidence and idempotent transfers."""
from contextlib import ExitStack, closing
from hashlib import sha256
from pathlib import Path
from support.paging import Pages
from support.static_snapshot import entry, write
import base64
import sqlite3
import sys
import tempfile

from support.harness import connect, invoke
baseline = b"# Retained handoff history\n<!-- loop-state:finished --> - Round 1 `review`: Check import\tAccepted\n"
messages = ["Reviewed Δ", "Second receipt ✓"]


def verify(binary, root):
    src, dst = root / "origin", root / "recipient"
    src.mkdir()
    dst.mkdir()
    folder = root / "snapshot/files"
    folder.mkdir(parents=True)
    (folder / "log.md").write_bytes(baseline)
    (folder / "diagram.bin").write_bytes(b"\0\xfe proof")
    (folder / "draft.bin").write_bytes(b"draft")
    write(folder.parent, [entry("release","Transfer history",desc="Keep original evidence."),
          dict(record="log", author={"kind": "owner"}, owner="release", text="Initial evidence", artifact="proof-1"),
          dict(record="flow", owner="release", state="closed", outcome="Accepted"),
          dict(record="budget", owner="release", initial=0, used=1, cap=3),
          dict(record="pass", owner="release", round=1, key="review", assignment="Check import", outcome="Accepted")],
          [(folder / "log.md", "log.md", "release"), (folder / "draft.bin", "diagram.bin", "release"),
           (folder / "diagram.bin", "diagram.bin", "release")])
    reference = src / "review.txt"
    reference.write_text("Signed review")

    curator = {"kind":"agent","agent":"curator","session":"revision"}
    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "registry")
        for project in (src, dst):
            invoke(cli, project, "project", "add")
        invoke(cli, src, "project", "import", folder.parent)
        owner = api.call("task_list", src, children=True)["items"][0]["id"]
        api.call("artifact_link", src, author={"kind":"owner"}, task=owner, name="Reference", location=reference.name)
        proof = api.call("artifact_add", src, author={"kind":"owner"}, task=owner, name="Report", filename="proof.txt",
                         bytes_base64=base64.b64encode(b"Measured result").decode())
        for message in messages:
            api.call("task_log", src, task=owner, text=message, artifact="Report", author={"kind":"owner"})
        revised = api.call("artifact_add", src, author=curator, task=owner, name="Report", filename="proof.txt",
                           if_revision=proof["revision"], bytes_base64=base64.b64encode(b"Revised result").decode())

    def provenance(api, project, task_id):
        rows = {row["name"]: row for row in api.call("artifact_list", project, task=task_id)["items"]}
        shown = api.call("artifact_show", project, task=task_id, name="Report", versions=True)
        paged, cursor = [], {}
        pages_seen = Pages(len(shown["versions"]))
        while cursor is not None:
            page = api.call("artifact_show", project, task=task_id, name="Report", versions=True, limit=1, **cursor)
            assert len(page["versions"]) == 1 and page["more"] == (page["next_cursor"] is not None), page
            pages_seen.accept(page["versions"], page["next_cursor"])
            paged += page["versions"]
            cursor = {"cursor": page["next_cursor"]} if page["more"] else None
        assert paged == shown["versions"] and shown["next_cursor"] is None, (paged, shown)
        return ({name: (row["author"], row["recorded_at"], row["version_count"]) for name, row in rows.items()},
                shown["versions"], shown["more"])


    def read_log(api, project, task_id):
        assembled = bytearray()
        digest = sha256(baseline).hexdigest()
        info = api.call("artifact_show", project, task=task_id, name="log.md")
        assert info["sha256"] == digest
        for offset in range(0, len(baseline), 7):
            part = api.call("artifact_read", project, task=task_id, name="log.md",
                            offset=offset, length=7, revision=info["revision"])
            assembled.extend(base64.b64decode(part["bytes_base64"], validate=True))
        assert bytes(assembled) == baseline
        history = api.call("task_history", project, task=task_id)["events"]
        pin = next(event["artifact"] for event in history if event.get("text") == "Initial evidence")
        assert (pin["project"], pin["task_id"]) == (str(project), task_id)
        assert Path(pin["path"]).read_bytes() == b"draft"
        current = api.call("artifact_show", project, task=task_id, name="diagram.bin")
        assert current["revision"] != pin["revision"]
        assert Path(current["path"]).read_bytes() == b"\0\xfe proof"
        native = [event for event in history if event["type"] == "log" and event["text"] in messages]
        assert [event["text"] for event in native] == list(reversed(messages))
        for event in native:
            pin = event["artifact"]
            assert (pin["project"], pin["task_id"], pin["revision"]) == (str(project), task_id, proof["revision"])
            assert Path(pin["path"]).read_bytes() == b"Measured result"
        assert (folder / "log.md").read_bytes() == baseline

    move = dict(task=owner, to_project=str(dst), request_key="whole-task")
    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "registry")
        invoke(cli, src, "project", "add")
        read_log(api, src, owner)
        before = provenance(api, src, owner)
        rows, versions, more = before
        assert rows["Report"][:1] == (curator,) and rows["Report"][2] == 2 and not more, before
        assert [(v["revision"], v["author"]) for v in versions] == [(revised["revision"], curator),
                                                                    (proof["revision"], {"kind":"owner"})], versions
        assert all(v["recorded_at"] for v in versions) and versions[0]["sha256"] == revised["sha256"]
        assert rows["log.md"][0] == rows["diagram.bin"][0] == {"kind": "owner"}, rows
        assert rows["diagram.bin"][2] == 2, rows
        api.call("flow_pass_finish", src, author={"kind":"owner"}, task=owner, key="review", outcome="Accepted")
        obstruction = dst / ".ori/tasks/HANDOFF-01"
        obstruction.mkdir(parents=True)
        moved = api.call("task_move", src, author={"kind":"owner"}, **move)
        assert obstruction.is_dir() and not list(obstruction.iterdir())
        destination_id = moved["id"]
        assert moved["mapping"] == [{"source_project": str(src), "source_id": owner, "destination_project": str(dst), "destination_id": destination_id}]
        api.call("task_show", src, task=owner, error="not_found")

    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "registry")
        move_reply = api.call("task_move", src, author={"kind":"owner"}, **move)
        assert move_reply == moved
        read_log(api, dst, destination_id)
        assert provenance(api, dst, destination_id) == before
        linked = api.call("artifact_show", dst, task=destination_id, name="Reference")
        assert Path(linked["location"]) == reference
        assert api.call("artifact_show", dst, task=destination_id, name="Report", revision=proof["revision"])["sha256"] == proof["sha256"]
        api.call("task_archive", dst, task=destination_id, reason="Deferred", archive_disposition="cancelled", author={"kind":"owner"})
        read_log(api, dst, destination_id)
        api.call("task_reopen", dst, task=destination_id, reason="Review available", author={"kind":"owner"}, next="Resume")
        read_log(api, dst, destination_id)
        original = api.call("artifact_read", dst, task=destination_id, name="diagram.bin", offset=0, length=64)
        assert base64.b64decode(original["bytes_base64"]) == b"\0\xfe proof"
        onward = root / "third"
        onward.mkdir()
        invoke(cli, onward, "project", "add")
        args = dict(task=destination_id, to_project=str(onward), request_key="second-transfer")
        transferred = api.call("task_move", dst, author={"kind":"owner"}, **args)
        read_log(api, onward, transferred["id"])
        move_reply = api.call("task_move", dst, author={"kind":"owner"}, **args)
        assert move_reply == transferred


def collision(binary, root, same_bytes):
    source, resident, destination = [root / name for name in ("one", "two", "three")]
    for project in (source, resident, destination):
        project.mkdir(parents=True)

    owners = {}
    proofs = {}
    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "registry")
        for project in (source, resident, destination):
            invoke(cli, project, "project", "add")
        for project in (source, resident):
            owners[project] = api.call("task_add", project, type="task", title="Artifact owner", desc="Retain proof",
                author={"kind":"agent","agent":"test","session":"collision"})["id"]
            data = b"same" if same_bytes else project.name.encode()
            proofs[project] = api.call("artifact_add", project, author={"kind":"owner"}, task=owners[project], name="proof",
                filename="proof.bin", bytes_base64=base64.b64encode(data).decode())
        revision = proofs[resident]["revision"]
        assert proofs[source]["revision"] == revision
        holder = api.call("task_add", resident, type="defect", title="Holder", desc="Historical finding",
            author={"kind":"agent","agent":"test","session":"collision"}, artifact_owner=owners[resident],
            artifact="proof", artifact_revision=revision)["id"]
        api.call("task_log", resident, task=holder, text="Recorded proof", artifact="proof",
            artifact_owner=owners[resident], artifact_revision=revision, author={"kind":"owner"})

    with ExitStack() as stack:
        cli, api = connect(stack, binary, root / "registry")
        for project in (source, resident):
            invoke(cli, project, "project", "add")
        # A resident history/finding pin must prevent its owning version leaving the backup.
        target = owners[resident]

        def snapshot(project):
            with closing(sqlite3.connect(project / ".ori/ledger.db")) as db:
                return [db.execute(f"SELECT * FROM {table} ORDER BY 1").fetchall() for table in
                    ("task_project", "task_ids", "work_nodes", "work_events", "artifact_versions", "event_artifacts", "finding_artifacts")]

        before = [snapshot(p) for p in (resident, destination)]
        blocked = api.call("task_move", resident, author={"kind":"owner"}, task=target, to_project=str(destination), error="conflict")
        assert holder in blocked["message"] and target in blocked["message"]
        assert [snapshot(p) for p in (resident, destination)] == before
        assert not api.call("task_list", destination)["items"]
        api.call("task_move", source, author={"kind":"owner"}, task=owners[source], parent=holder, to_project=str(resident))
        move = dict(task=holder, to_project=str(destination), request_key="holder-move")
        moved = api.call("task_move", resident, author={"kind":"owner"}, **move)
        move_reply = api.call("task_move", resident, author={"kind":"owner"}, **move)
        assert move_reply == moved
        finding = api.call("task_show", destination, task=moved["id"])
        event = next(item for item in api.call("task_history", destination, task=moved["id"])["events"]
                     if item["type"] == "log")
        for pin in (finding["artifact"], event["artifact"]):
            assert (pin["project"], pin["task_id"], pin["revision"]) == (str(resident), target, revision), pin
            assert Path(pin["path"]).read_bytes() == (b"same" if same_bytes else resident.name.encode())


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        binary = str(Path(sys.argv[1]).resolve(strict=True))
        root = Path(tmp).resolve()
        verify(binary, root)
        for same_bytes in (False, True):
            collision(binary, root / f"collision-{same_bytes}", same_bytes)
    print("Verified immutable Markdown logs, pinned revisions, equal revision numbers, transfer rollback and replay.")
