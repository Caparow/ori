#!/usr/bin/env python3
"""Time registration and explicit import on fresh copies of a static snapshot."""
import argparse
from contextlib import closing, ExitStack
from datetime import datetime, timezone
import hashlib
import json
import os
from pathlib import Path
import platform
from support.daemon import Daemon
from support.registration import launch
import shutil
import sqlite3
import subprocess
import sys
import time


def clone(source, project):
    project.mkdir(parents=True)
    dest = project / "snapshot"
    if sys.platform == "darwin":
        subprocess.run(["/bin/cp", "-cRp", source, dest], check=True, timeout=300)
    elif sys.platform.startswith("linux"):
        subprocess.run(["cp", "--reflink=auto", "-a", source, dest], check=True, timeout=300)
    else:
        shutil.copytree(source, dest, symlinks=True)


UNOBSERVED = object()
IMPORT_SECONDS = 300


def observed_state(database, project):
    try:
        with closing(sqlite3.connect(database.as_uri() + "?mode=ro", uri=True, timeout=0.025)) as db:
            return db.execute(
                "SELECT generation FROM project_state WHERE project=?", (str(project),)
            ).fetchone()
    except sqlite3.OperationalError as error:
        if "locked" in str(error):
            return UNOBSERVED
        if any(s in str(error) for s in ("no such table", "unable to open")):
            return None
        raise


def namespace(database):
    digest = hashlib.sha256()
    with closing(sqlite3.connect(database.as_uri() + "?mode=ro", uri=True)) as db:
        assert db.execute("PRAGMA quick_check").fetchall() == [("ok",)]
        assert not db.execute("PRAGMA foreign_key_check").fetchall()
        rows = db.execute(
            "SELECT json_extract(n.data,'$.title'),n.kind,s.status,n.archived FROM work_nodes n "
            "JOIN entry_status s ON s.entry_id=n.id ORDER BY 1,2,3,4"
        )
        count = 0
        for row in rows:
            digest.update(json.dumps(row, separators=(",", ":")).encode() + b"\n")
            count += 1
    return {"tasks": count, "task_sha256": digest.hexdigest()}


def measure(source, directory, binary, workers):
    project = directory / "project"
    clone(source, project)
    database = project / ".ori/ledger.db"
    env = dict(os.environ, ORI_HOME=str(directory / "home"))
    env.pop("ORI_WORKERS", None)
    if workers is not None:
        env["ORI_WORKERS"] = str(workers)
    with ExitStack() as stack:
        server = Daemon(stack, binary, directory / "home", env)
        cli = server.cli
        daemon = server.process
        result = {
            "binary": str(binary), "workers": workers, "platform": platform.platform(),
            "logical_cpus": os.cpu_count(), "start_utc": datetime.now(timezone.utc).isoformat(),
            "load_start": os.getloadavg(),
        }
        start = time.monotonic()
        subprocess.run([*cli, "project", "add"], cwd=project, env=env, capture_output=True, check=True, timeout=300)
        result["registration_seconds"] = time.monotonic() - start
        start = time.monotonic()
        client = launch(stack, [*cli, "project", "import", "snapshot"], project, env=env)
        committed = None
        previous = 0.0
        while True:
            before = time.monotonic() - start
            if before >= IMPORT_SECONDS:
                raise TimeoutError("Import client did not finish")
            if committed is None:
                state = observed_state(database, project)
                if state == (2,):
                    boundary = [previous, time.monotonic() - start]
                    committed = boundary
                if state is not UNOBSERVED:
                    previous = before
            try:
                _, error = client.communicate(timeout=0.2)
                break
            except subprocess.TimeoutExpired:
                pass
        done = time.monotonic() - start
        result.update(
            load_end=os.getloadavg(), exit=client.returncode, diagnostic=error,
            sql_committed_seconds=committed,
            cli_finished_seconds=done,
        )
        if client.returncode == 0:
            state = observed_state(database, project)
            assert state == (2,), state
            if committed is None:
                result["sql_committed_seconds"] = [previous, done]
        daemon.terminate()
        deadline = time.monotonic() + 10
        while True:
            pid, status, usage = os.wait4(daemon.pid, os.WNOHANG)
            if pid:
                daemon.returncode = os.waitstatus_to_exitcode(status)
                break
            if time.monotonic() >= deadline:
                raise TimeoutError("Registration daemon did not exit")
            time.sleep(.01)
    result.update(
        daemon_peak_rss_bytes=usage.ru_maxrss * (1 if sys.platform == "darwin" else 1024),
        daemon_user_seconds=usage.ru_utime, daemon_kernel_seconds=usage.ru_stime,
    )
    if client.returncode == 0:
        result["namespace"] = namespace(database)
    (directory / "result.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result), flush=True)
    if client.returncode:
        raise RuntimeError(error)
    return result["namespace"]


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True, help="frozen static snapshot directory")
    parser.add_argument("--output", type=Path, required=True, help="new directory for independent runs")
    parser.add_argument("--reference", type=Path, help="reference binary supporting static import")
    parser.add_argument("--ori", type=Path, required=True, help="candidate ori binary")
    parser.add_argument("--workers", type=int, nargs="+", default=[1, 2, 4])
    args = parser.parse_args()
    source = args.source.resolve(strict=True)
    output = args.output.resolve()
    if output.is_relative_to(source):
        parser.error("output must be outside the source directory")
    if any(n < 1 or n > 16 for n in args.workers):
        parser.error("workers must be between 1 and 16")
    output.mkdir(parents=True)
    cells = [(args.ori, n) for n in args.workers]
    if args.reference:
        cells.insert(0, (args.reference, None))
    reference = None
    for index, (binary, workers) in enumerate(cells):
        dest = output / f"{index:02d}-{workers or 'reference'}"
        summary = measure(source, dest, binary.resolve(strict=True), workers)
        if reference is None:
            reference = summary
        else:
            assert summary == reference, (summary, reference)
