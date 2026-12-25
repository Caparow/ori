"""Interrupt initial schema or WAL writes, then validate and retry the persisted database."""
from contextlib import closing, ExitStack
from pathlib import Path
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile

from support.daemon import start_daemon
from support.harness import invoke
from support.registration import pause_rename, wait_until

def concurrent_first_frame(binary, root, source):
    race = root / "concurrent"
    race.mkdir()
    project = race / "project"
    shutil.copytree(source, project)
    path = project / ".ori/ledger.db"
    arm, entered, release, env = pause_rename(
        race, "validate-first-frame", source=Path(__file__).parent / "support/pause-db-init.c"
    )
    env["ORI_TEST_HEADER_OPEN"] = str(path)
    with ExitStack() as stack:
        client = start_daemon(stack, binary, race / "home", env)
        arm.touch()
        pending = subprocess.Popen([*client, "project", "add"], cwd=project, text=True,
                                   stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        try:
            wait_until(entered.exists, "validation did not open the checkpointed database")
            with closing(sqlite3.connect(path)) as writer:
                writer.execute("PRAGMA user_version=41")
                assert path.with_name("ledger.db-wal").stat().st_size > 32
                release.touch()
                out, err = pending.communicate(timeout=15)
                assert pending.returncode and ("changed" in err or "version 41" in err), (out, err)
                assert json.loads(invoke(client, project, "project", "list", "--json"))["projects"] == []
                assert writer.execute("PRAGMA user_version").fetchone() == (41,)
        finally:
            release.touch()
            pending.communicate(timeout=15)


binary = str(Path(sys.argv[1]).resolve(strict=True))
for role, wal_header in (("home", False), ("project", False), ("home", True), ("project", True)):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp).resolve()
        home = root / "home"
        project = root / "project"
        project.mkdir()
        arm, entered, release, env = pause_rename(
            root, "ledger.db-wal" if wal_header else "ledger.db-journal", source=Path(__file__).parent / "support/pause-db-init.c"
        )
        env["TMPDIR"] = str(root)
        if wal_header:
            base = home if role == "home" else project / ".ori"
            wal = base / "ledger.db-wal"
            env["ORI_TEST_WAL_PATH"] = str(wal)
        if role == "home" and not wal_header:
            arm.touch()
        proc = subprocess.Popen([binary, "--port", "0", "serve"], env=dict(env, ORI_HOME=str(home)),
                                stderr=subprocess.PIPE, text=True)
        registering = None
        try:
            if role == "project" or wal_header:
                port = re.search(r"127\.0\.0\.1:(\d+)/", proc.stderr.readline())[1]
                arm.touch()
                client = [binary, "--port", port]
                args = ["project", "add"]
                if wal_header and role == "project":
                    invoke(client, project, *args)
                    args = ["task", "add", "--type", "task", "--title", "First write"]
                registering = subprocess.Popen([*client, *args],
                                               cwd=project, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
            wait_until(entered.exists, f"{role} initial header transaction did not pause")
        finally:
            proc.kill()
            proc.wait(timeout=10)
            proc.stderr.close()
            if registering:
                registering.communicate(timeout=10)
        if wal_header:
            assert wal.stat().st_size == 32, (role, wal.stat())
        if role == "project" and wal_header:
            concurrent_first_frame(binary, root, project)
        with ExitStack() as stack:
            client = start_daemon(stack, binary, home, os.environ)
            invoke(client, project, "project", "add")
print("Home and project creation recover from termination before the first database commit and after writing a WAL header without frames.")
