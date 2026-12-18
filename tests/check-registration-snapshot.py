#!/usr/bin/env python3
"""Change a source while its first immutable object is waiting for publication."""
from contextlib import closing, ExitStack
import json
import os
from pathlib import Path
from support.static_snapshot import write
import runpy
from support.daemon import start_daemon
import sqlite3
import subprocess
import sys
import tempfile

tests = Path(__file__).resolve().parent
fixture = runpy.run_path(str(tests / "support/registration.py"))


def check(binary, directory, change):
    project = directory / "project"
    evidence = project / "snapshot" / "files"
    evidence.mkdir(parents=True)
    source = evidence / "proof.bin"
    source.write_bytes(b"original")
    arm, entered, release, env = fixture["pause_rename"](
        directory, source.name, source=tests / "support" / "pause-import.c"
    )
    env["ORI_WORKERS"] = "2"
    if change == "crash":
        env["ORI_TEST_IMPORT_CRASH"] = "1"
    with ExitStack() as stack:
        client = start_daemon(stack, binary, directory / "registry", env)
        snapshot = write(evidence.parent, [], [(source, "proof.bin", None)])
        fixture["call"](client, project, "project", "add")
        if change in ("task", "upload"):
            peer = start_daemon(stack, binary, directory / "second", os.environ)
            fixture["call"](peer, project, "project", "add")
            api = runpy.run_path(str(tests / "check-decisions.py"))["Mcp"](peer)
        arm.touch()
        register = subprocess.Popen(
            client + ["project", "import", snapshot], cwd=project, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True
        )
        sql = project / ".ori/ledger.db"
        try:
            fixture["wait_until"](entered.exists, "first object was not parked")
            with closing(sqlite3.connect(sql, timeout=0.2)) as db:
                db.execute("BEGIN IMMEDIATE")
                assert db.execute("SELECT count(*) FROM artifact_versions").fetchone() == (0,)
                assert not db.execute("SELECT name FROM sqlite_schema WHERE name='records'").fetchone()
                if change == "sql":
                    db.execute("CREATE TABLE owner_probe(value INTEGER)")
                    db.execute("INSERT INTO owner_probe VALUES(123)")
                db.commit()
            if change == "source":
                source.write_bytes(b"changed source")
            elif change == "task":
                saved = api.add_task(project, "Intervening write", "Keep this")
            elif change == "upload":
                begin = dict(name="uncommitted", filename="draft.bin", request_key="upload")
                handle = api.call("artifact_upload_begin", project, **begin)
            elif change == "reply":
                register.kill()
            assert json.loads(fixture["call"](client, project, "project", "list", "--json"))["projects"] == [str(project)]
        finally:
            release.touch()
            out, err = register.communicate(timeout=15)
        if change == "crash":
            stack.close()
            assert register.returncode
            with closing(sqlite3.connect(sql)) as db:
                assert db.execute("SELECT count(*) FROM artifact_versions").fetchone() == (0,)
            storage = project / ".ori/storage"
            managed, = storage.glob("[0-9a-f]*/proof.bin")
            before = managed.stat().st_ino
            client = start_daemon(stack, binary, directory / "registry", os.environ)
            fixture["call"](client, project, "project", "import", snapshot)
            assert managed.stat().st_ino == before and managed.read_bytes() == source.read_bytes()
            assert not list(storage.glob(".import-*/object-*"))
            return
        if change == "reply":
            def committed():
                with closing(sqlite3.connect(sql)) as db:
                    return db.execute("SELECT generation FROM project_state").fetchone() == (2,)
            fixture["wait_until"](committed, "lost reply did not commit")
            stack.close()
            client = start_daemon(stack, binary, directory / "registry", os.environ)
            fixture["call"](client, project, "project", "import", snapshot)
            assert committed()
            return
        assert register.returncode != 0 and "conflict:" in out + err, (out, err)
        with closing(sqlite3.connect(sql)) as db:
            assert db.execute("SELECT count(*) FROM artifact_versions").fetchone() == (0,)
            if change == "sql":
                assert db.execute("SELECT value FROM owner_probe").fetchall() == [(123,)]
        assert json.loads(fixture["call"](client, project, "project", "list", "--json"))["projects"] == [str(project)]
        if change == "task":
            assert api.call("task_show", project, task=saved)["title"] == "Intervening write"
            return
        if change == "upload":
            assert api.call("artifact_upload_begin", project, **begin) == handle
            return
        write(snapshot, [], [(source, "proof.bin", None)])
        fixture["call"](client, project, "project", "import", snapshot)
        if change == "sql":
            with closing(sqlite3.connect(sql)) as db:
                assert db.execute("SELECT value FROM owner_probe").fetchall() == [(123,)]
        assert source.read_bytes() == (b"original" if change == "sql" else b"changed source")


if __name__ == "__main__":
    binary = str(Path(sys.argv[1]).resolve(strict=True))
    for change in ("sql", "source", "task", "upload", "reply", "crash"):
        with tempfile.TemporaryDirectory(prefix="ori-import-snapshot-") as tmp:
            check(binary, Path(tmp).resolve(), change)
    print("Private import leaves live SQL writable, rejects changed inputs, and retries successfully.")
