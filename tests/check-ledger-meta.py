"""Verify project metadata through registration, restore and conflicting paths."""
from contextlib import ExitStack, closing
import json
import os
from pathlib import Path
import re
import runpy
import sqlite3
import subprocess
import sys
import tempfile


support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
hooks = runpy.run_path(str(Path(__file__).with_name("support") / "registration.py"))
binary = str(Path(sys.argv[1]).resolve(strict=True))
version = subprocess.check_output([binary, "--version"], text=True).strip().split()[-1]
expected = dict(meta_version=1, ori_version=version, application_id=0x4F525031,
                database_format=1, project_key="ORI")


def fingerprint(path):
    stat = path.lstat()
    return stat.st_ino, stat.st_mtime_ns, stat.st_size, path.read_bytes()


def verify(project):
    base = project / ".ori"
    path = base / "ledger.meta"
    assert json.loads(path.read_bytes()) == expected
    with closing(sqlite3.connect(base / "ledger.db")) as db:
        values = db.execute("SELECT application_id,user_version,key FROM pragma_application_id,"
                            "pragma_user_version,task_project WHERE slot=1").fetchone()
        assert values == (expected["application_id"], expected["database_format"], expected["project_key"])
        assert not db.execute("SELECT name FROM sqlite_schema WHERE name='records'").fetchone()
    return fingerprint(path)


def refuse(cli, project, *args):
    result = subprocess.run(cli + list(args), cwd=project, capture_output=True, text=True, timeout=20)
    assert result.returncode != 0, (args, result.stdout, result.stderr)
    return result.stdout + result.stderr


def markdown(base):
    task = base / "tasks/WORK-01"
    task.mkdir(parents=True)
    (task / "tasks.md").write_text("# WORK-01 — Read metadata\n\n## Objective and acceptance\n\n"
                                 "Read metadata\n\n## Open work\n")
    (base / "tasks.md").write_text("# Active tasks\n\n| ID | Objective | State | Next action |\n"
                                  "| --- | --- | --- | --- |\n"
                                  "| [WORK-01](tasks/WORK-01/tasks.md) | Read metadata | Planned | Verify |\n")


def registration(cli, root):
    project = root / "fresh"
    project.mkdir()
    registration = support["Mcp"](cli).send("tools/call", {"name": "project_add", "arguments": {
        "project": str(project), "key": "ORI"}})
    assert not registration.get("isError"), registration
    original = verify(project)
    task = support["Mcp"](cli).add_task(project, "Inspect data", "Confirm unchanged metadata",
                                        request_key="stable-task")
    for _ in range(2):
        support["invoke"](cli, project, "project", "add")
        assert verify(project) == original
    moved = root / "relocated"
    base = moved / ".ori"
    base.mkdir(parents=True)
    with closing(sqlite3.connect(project / ".ori/ledger.db")) as src, \
         closing(sqlite3.connect(base / "ledger.db")) as dst:
        src.backup(dst)
    support["invoke"](cli, moved, "project", "add")
    verify(moved)
    assert support["Mcp"](cli).call("task_show", moved, task=task)["id"] == task
    meta = base / "ledger.meta"
    meta.write_text(json.dumps(dict(expected, project_key="OLD", ori_version="0.0.1")))
    support["invoke"](cli, moved, "project", "add")
    restored = verify(moved)
    meta.unlink()
    support["invoke"](cli, moved, "project", "add")
    assert verify(moved)[-1] == restored[-1]
    assert not (root / "registry/ledger.meta").exists()


def markdown_registration(cli, root):
    project = root / "markdown"
    base = project / "agents/ledger"
    base.mkdir(parents=True)
    markdown(base)
    support["invoke"](cli, project, "project", "add", "--key", "ORI")
    verify(project)
    assert not support["Mcp"](cli).call("task_list", project)["items"]


def conflicts(cli, root):
    owner = root / "owner"
    owner.write_text(json.dumps(expected))
    initial = fingerprint(owner)
    cases = (
        ("empty", "malformed"), ("empty", "future"), ("empty", "oversized"),
        ("markdown", "extra"), ("markdown", "symlink"), ("markdown", "directory"),
        ("empty", "hardlink"), ("markdown", "wrong_role"), ("empty", "future_format"),
        ("current", "fifo"),
    )
    for n, (kind, occupant) in enumerate(cases):
        project = root / f"conflict-{n}"
        base = project / ".ori"
        source = None
        base.mkdir(parents=True)
        if kind == "markdown":
            markdown(base)
            source = base / "tasks.md"
        if kind == "current":
            support["invoke"](cli, project, "project", "add", "--key", "ORI")
            (base / "ledger.meta").unlink()
        meta = base / "ledger.meta"
        before_source = fingerprint(source) if source else None
        changes = {"future": {"meta_version": 2}, "extra": {"secret": "unrelated"},
                   "wrong_role": {"application_id": 0x4F524948}, "future_format": {"database_format": 999}}
        if occupant == "hardlink":
            os.link(owner, meta)
        elif occupant == "symlink":
            meta.symlink_to(owner)
        elif occupant == "directory":
            meta.mkdir()
        elif occupant == "fifo":
            os.mkfifo(meta)
        elif occupant == "oversized":
            with meta.open("wb") as stream:
                stream.write(b" " * (8 * 1024 * 1024))
                stream.write(json.dumps(expected).encode())
        elif occupant in changes:
            meta.write_text(json.dumps(dict(expected, **changes[occupant])))
        else:
            meta.write_text("{" if occupant == "malformed" else "Owner's file")
        before = meta.lstat()
        detail = refuse(cli, project, "project", "add", "--key", "ORI")
        assert "conflict" in detail and "ledger.meta" in detail, detail
        after = meta.lstat()
        assert (after.st_ino, after.st_mtime_ns, after.st_size) == (before.st_ino, before.st_mtime_ns, before.st_size)
        assert fingerprint(owner) == initial
        if source:
            assert fingerprint(source) == before_source
        if kind != "current":
            assert not (base / "ledger.db").exists()

    for pragma in ("application_id=123", "user_version=999"):
        project = root / pragma
        base = project / ".ori"
        base.mkdir(parents=True)
        with closing(sqlite3.connect(base / "ledger.db")) as db:
            db.executescript(f"PRAGMA application_id={expected['application_id']}; "
                             f"PRAGMA user_version={expected['database_format']}; PRAGMA {pragma}")
        (base / "ledger.meta").write_text(json.dumps(expected))
        original = fingerprint(base / "ledger.meta")
        refuse(cli, project, "project", "add")
        assert fingerprint(base / "ledger.meta") == original


def race(root, recognized):
    project = root / "race"
    base = project / ".ori"
    base.mkdir(parents=True)
    meta = base / "ledger.meta"
    if recognized:
        meta.write_text(json.dumps(dict(expected, ori_version="0.0.1")))
    arm, entered, release, env = hooks["pause_rename"](
        root, "ledger.meta" if sys.platform == "darwin" else "before-metadata",
        source=Path(__file__).with_name("support") / "pause-metadata.c")
    with ExitStack() as stack:
        cli = support["start"](stack, binary, root / "registry", env)
        arm.touch()
        result = subprocess.Popen(cli + ["project", "add", "--key", "ORI"], cwd=project,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
        try:
            hooks["wait_until"](entered.exists, "registration did not reach metadata publication")
            if recognized:
                meta.unlink()
            meta.write_text("Owner replaced metadata")
        finally:
            release.touch()
            out, err = result.communicate(timeout=20)
        assert result.returncode and "committed" in out + err and "resume" in out + err, (out, err)
        assert meta.read_text() == "Owner replaced metadata"
        def state():
            with closing(sqlite3.connect(base / "ledger.db")) as db:
                return (db.execute("SELECT id,parent,data FROM work_nodes ORDER BY id").fetchall(),
                        db.execute("SELECT * FROM task_project").fetchall(),
                        db.execute("SELECT * FROM work_events ORDER BY id").fetchall())
        before = state()
        assert not before[0] and len(before[1]) == 1
        meta.unlink()
        support["invoke"](cli, project, "project", "add")
        verify(project)
        assert state() == before


def killed(root, *, replace, after):
    project = root / "project"
    project.mkdir()
    base = project / ".ori"
    if replace:
        with ExitStack() as stack:
            cli = support["start"](stack, binary, root / "registry", os.environ)
            support["invoke"](cli, project, "project", "add", "--key", "ORI")
        (base / "ledger.meta").write_text(json.dumps(dict(expected, ori_version="0.0.1")))
    name = "after-metadata" if after else ("ledger.meta" if sys.platform == "darwin" else "before-metadata")
    arm, entered, release, env = hooks["pause_rename"](
        root, name, source=Path(__file__).with_name("support") / "pause-metadata.c")
    with subprocess.Popen([binary, "--port", "0", "serve"], text=True, stderr=subprocess.PIPE,
                          env=dict(env, ORI_HOME=str(root / "registry"))) as daemon:
        try:
            port = re.search(r"127\.0\.0\.1:(\d+)/", daemon.stderr.readline())[1]
            arm.touch()
            with subprocess.Popen([binary, "--port", port, "project", "add", "--key", "ORI"], cwd=project,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE) as register:
                try:
                    hooks["wait_until"](entered.exists, f"metadata replacement={replace} after={after}")
                    stages = list(base.glob(".ori-ledger-meta-*"))
                    assert len(stages) == 1, stages
                    entries = list(stages[0].iterdir())
                    if after:
                        assert json.loads((base / "ledger.meta").read_bytes()) == expected
                        if replace:
                            assert len(entries) == 1 and json.loads(entries[0].read_bytes())["ori_version"] == "0.0.1"
                    else:
                        assert len(entries) == 1 and json.loads(entries[0].read_bytes()) == expected
                finally:
                    daemon.kill()
                    daemon.wait()
                    release.touch()
                register.communicate(timeout=10)
        finally:
            daemon.kill()
    unrelated = base / ".tmp-owner"
    unrelated.write_text("owner file")
    with ExitStack() as stack:
        cli = support["start"](stack, binary, root / "registry", os.environ)
        support["invoke"](cli, project, "project", "add")
        verify(project)
    assert not list(base.glob(".ori-ledger-meta-*")) and unrelated.read_text() == "owner file"


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-meta-") as tmp, ExitStack() as stack:
        root = Path(tmp).resolve()
        cli = support["start"](stack, binary, root / "registry", os.environ)
        registration(cli, root)
        markdown_registration(cli, root)
        conflicts(cli, root)
    for recognized in (False, True):
        with tempfile.TemporaryDirectory(prefix="ori-meta-race-") as tmp:
            race(Path(tmp).resolve(), recognized)
        for after in (False, True):
            with tempfile.TemporaryDirectory(prefix="ori-meta-kill-") as tmp:
                killed(Path(tmp).resolve(), replace=recognized, after=after)
    print("Verified metadata publication, relocation, conflicts and registration recovery.")
