"""Check the project reader, native headers and repeat registration on disposable projects."""
import argparse
from contextlib import closing, ExitStack
import json
import os
from pathlib import Path
import re
import sqlite3
import subprocess
import tempfile

from support.daemon import start_daemon
PROJECT_ID = 0x4F525031
HOME_ID = 0x4F524831
HOME_VERSION = 1
PROJECT_VERSION = 3


PROJECT_TABLES = set("""
artifact_bindings artifact_hashes artifact_move_ids artifact_names artifact_pending_hash artifact_reclamation artifact_upload_chunks
artifact_uploads artifact_versions corpus_changes corpus_origin entry_status_history entry_text event_artifacts
finding_artifacts moved_event_pins moved_pass_keys native_clock native_receipts pass_budget_origin
project_state search_commits subtree_move subtree_move_receipts task_affected task_ids
task_links task_log_messages task_project task_questions task_tags task_types work_budgets work_events project_events project_import
work_flow_periods work_flows work_nodes work_passes work_wait_keys
""".split())
HOME_TABLES = {"projects", "project_files", "subtree_moves"}


def schema(path, expected):
    with closing(sqlite3.connect(path.as_uri() + "?mode=ro", uri=True)) as db:
        tables = {name for schema, name, kind, *_ in db.execute("PRAGMA table_list")
                  if schema == "main" and kind in ("table", "virtual") and not name.startswith("sqlite_")}
        assert tables == expected, (path, tables - expected, expected - tables)
        assert db.execute("PRAGMA integrity_check").fetchall() == [("ok",)]
        assert db.execute("PRAGMA foreign_key_check").fetchall() == []


def cli(client, project, *args):
    proc = subprocess.run([*client, *args], cwd=project, text=True, capture_output=True, timeout=20)
    assert proc.returncode == 0, (args, proc.stderr, proc.stdout)
    return proc.stdout


def header(path):
    with closing(sqlite3.connect(path.as_uri() + "?mode=ro", uri=True)) as db:
        return tuple(db.execute(f"PRAGMA {p}").fetchone()[0] for p in ("application_id", "user_version"))


def write_header(path, app_id, version, wal):
    path.parent.mkdir(parents=True)
    with closing(sqlite3.connect(path)) as db:
        if wal:
            assert db.execute("PRAGMA journal_mode=WAL").fetchone() == ("wal",)
        db.execute(f"PRAGMA application_id={app_id}")
        db.execute(f"PRAGMA user_version={version}")


def check_rejection(output, path, found, expected):
    message = output.lower()
    assert str(path).lower() in message, output
    for label, (app_id, version) in (("found", found), ("expected", expected)):
        assert re.search(rf"\b{label} application {app_id:#010x} version {version}\b", message), output


def live_wal_registration(binary, directory):
    project = directory / "project"
    project.mkdir(parents=True)
    home = directory / "home"
    with ExitStack() as stack:
        client = start_daemon(stack, str(binary), home, os.environ)
        cli(client, project, "project", "add")
    path = project / ".ori/ledger.db"
    unavailable = directory / "unavailable"
    unavailable.write_text("no temporary directory")
    with closing(sqlite3.connect(path)) as writer:
        writer.execute("CREATE TABLE owner_probe(value)")
        for index in range(2):
            writer.execute("INSERT INTO owner_probe VALUES(?)", (index,))
            writer.commit()
            assert path.with_name("ledger.db-wal").stat().st_size > 0
            with ExitStack() as stack:
                client = start_daemon(stack, str(binary), home, dict(os.environ, TMPDIR=str(unavailable)))
                from concurrent.futures import ThreadPoolExecutor
                with ThreadPoolExecutor(max_workers=6) as pool:
                    calls = [pool.submit(cli,client,project,"project","add") for _ in range(3)]
                    for seq in range(3):
                        calls.append(pool.submit(cli,client,project,"task","add","--type","task",
                            "--title",f"Concurrent {index}/{seq}","--desc","Active WAL writer",
                            "--author","test","--session","mixed","--json"))
                    for call in calls:
                        call.result()
        assert writer.execute("SELECT value FROM owner_probe ORDER BY value").fetchall() == [(0,), (1,)]


def rejected_warm_wal(binary, directory):
    project = directory / "project"
    project.mkdir(parents=True)
    with ExitStack() as stack:
        client = start_daemon(stack,str(binary),directory/"home",os.environ)
        cli(client,project,"project","add")
        cli(client,project,"task","add","--type","task","--title","Warm connection",
            "--desc","Hold the normal writer mapping","--author","test","--session","warm")
        path=project/".ori/ledger.db"
        with closing(sqlite3.connect(path)) as writer:
            writer.execute("PRAGMA user_version=77")
            before={p.name:p.read_bytes() for p in path.parent.glob("ledger.db*")}
            result=subprocess.run([*client,"project","add"],cwd=project,capture_output=True,text=True,timeout=10)
            assert result.returncode, result
            check_rejection(result.stderr,path,(PROJECT_ID,77),(PROJECT_ID,PROJECT_VERSION))
            assert {p.name:p.read_bytes() for p in path.parent.glob("ledger.db*")} == before


def missing_author_check(binary, directory):
    project = directory / "project"
    project.mkdir(parents=True)
    home = directory / "home"
    with ExitStack() as stack:
        client = start_daemon(stack, str(binary), home, os.environ)
        cli(client,project,"project","add")
    path = project / ".ori/ledger.db"
    with closing(sqlite3.connect(path)) as writer:
        writer.executescript("DROP TABLE project_events;"
                             "CREATE TABLE project_events(id INTEGER PRIMARY KEY,event TEXT NOT NULL)")
        assert writer.execute("PRAGMA user_version").fetchone() == (PROJECT_VERSION,)
    expected = f"unsupported project schema at {path}: project_events author CHECK or table definition"
    assert list(path.parent.glob("ledger.db-*")) == []
    before = path.read_bytes()
    with ExitStack() as stack:
        client = start_daemon(stack, str(binary), home, os.environ)
        result = subprocess.run([*client,"project","add"],cwd=project,capture_output=True,text=True,timeout=10)
        assert result.returncode, result
        assert expected in result.stderr, result
        assert json.loads(cli(client, project, "project", "list", "--json"))["projects"] == [str(project)]
        tasks = subprocess.run([*client, "task", "list", "--project", project], cwd=project,
                               capture_output=True, text=True, timeout=10)
        assert tasks.returncode, tasks
        assert expected in tasks.stderr, tasks
        page = json.loads(cli(client, project, "timeline", "--all", "--json"))
        assert [row["project"] for row in page["unavailable"]] == [str(project)], page
        assert list(path.parent.glob("ledger.db-*")) == [] and path.read_bytes() == before


def rejected_project_schema(binary, root):
    for index, sql in enumerate(("DROP TABLE IF EXISTS project_events", "DROP TABLE IF EXISTS project_import",
                                 "ALTER TABLE project_import ADD COLUMN unexpected TEXT",
                                 "ALTER TABLE task_questions ADD COLUMN unexpected INTEGER NOT NULL",
                                 "DROP TABLE task_tags", "ALTER TABLE task_tags ADD COLUMN unexpected TEXT",
                                 "DROP TABLE artifact_reclamation", "ALTER TABLE artifact_reclamation ADD COLUMN unexpected TEXT",
                                 "DROP TABLE work_events", "DROP TABLE entry_status_history",
                                 "DROP TABLE task_log_messages", "DROP TABLE moved_event_pins",
                                 "ALTER TABLE project_events RENAME COLUMN event TO payload")):
        project = root / str(index)
        project.mkdir(parents=True)
        with ExitStack() as stack:
            cli(start_daemon(stack, str(binary), root / "initial", os.environ), project, "project", "add")
        base = project / ".ori"
        with closing(sqlite3.connect(base / "ledger.db")) as db:
            db.execute(sql)
        (base / ".gitignore").unlink()
        before = {p.name: p.read_bytes() for p in base.iterdir() if p.is_file()}
        with ExitStack() as stack:
            client = start_daemon(stack, str(binary), root / "retry", os.environ)
            result = subprocess.run([*client, "project", "add"], cwd=project,
                                    capture_output=True, text=True, timeout=10)
            assert result.returncode and "schema" in result.stderr, result
            assert not json.loads(cli(client, project, "project", "list", "--json"))["projects"]
        assert {p.name: p.read_bytes() for p in base.iterdir() if p.is_file()} == before


def rejected_headers(binary, directory):
    home = directory / "current-home"
    for role_id, old_id in ((HOME_ID, 0x4F524948), (PROJECT_ID, 0x4F524950)):
        version = HOME_VERSION if role_id == HOME_ID else PROJECT_VERSION
        wrong_role = PROJECT_ID if role_id == HOME_ID else HOME_ID
        rollback = [(old_id, 1), (old_id, 4), (old_id, 7), (wrong_role, 1),
                    (role_id, version + 1), (0, 0), (123456, 1)]
        cases = [(header, "rollback") for header in rollback]
        cases.extend([((0, 0), "empty"), ((123456, 2), "checkpointed-wal"),
                      ((role_id, version + 2), "wal-only"), ((role_id, version + 3), "wal-and-shm")])
        for case, (found, mode) in enumerate(cases):
            project = directory / f"case-{role_id}-{case}"
            target = project / "ledger.db" if role_id == HOME_ID else project / ".ori/ledger.db"
            if mode in ("wal-only", "wal-and-shm"):
                source = directory / f"wal-source-{role_id}-{case}" / "ledger.db"
                write_header(source, role_id, version, wal=True)
                with closing(sqlite3.connect(source)) as writer:
                    writer.execute(f"PRAGMA user_version={found[1]}")
                    target.parent.mkdir(parents=True)
                    for file in source.parent.glob("ledger.db*"):
                        if file.name != "ledger.db-shm" or mode == "wal-and-shm":
                            (target.parent / file.name).write_bytes(file.read_bytes())
                with closing(sqlite3.connect(target.as_uri() + "?immutable=1", uri=True)) as checkpoint:
                    assert checkpoint.execute("PRAGMA user_version").fetchone() == (version,)
            elif mode == "empty":
                target.parent.mkdir(parents=True)
                target.touch()
            else:
                write_header(target, *found, wal=mode == "checkpointed-wal")
            before = {p.name: p.read_bytes() for p in target.parent.glob("ledger.db*")}
            if role_id == HOME_ID:
                proc = subprocess.run([binary, "--port", "0", "serve"], capture_output=True, text=True,
                                      timeout=5, env=dict(os.environ, ORI_HOME=str(project)))
            else:
                with ExitStack() as stack:
                    client = start_daemon(stack, str(binary), home, os.environ)
                    listing = cli(client, project, "project", "list", "--json")
                    proc = subprocess.run([*client, "project", "add"], cwd=project,
                                          capture_output=True, text=True, timeout=10)
                    assert cli(client, project, "project", "list", "--json") == listing
            assert proc.returncode != 0, (target, found)
            check_rejection(proc.stderr + proc.stdout, target, found, (role_id, version))
            assert {p.name: p.read_bytes() for p in target.parent.glob("ledger.db*")} == before, target
            assert not (target.parent / "ledger.meta").exists(), target


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    binary = parser.parse_args().binary.resolve(strict=True)
    with tempfile.TemporaryDirectory(prefix="ori-headers-") as tmp:
        base = Path(tmp).resolve()
        rejected_headers(binary, base / "headers")
        rejected_project_schema(binary, base / "schemas")
        missing_author_check(binary, base / "missing-author-check")
        live_wal_registration(binary, base / "live-wal")
        rejected_warm_wal(binary, base / "warm-wal")
        project=base/"project"
        project.mkdir()
        with ExitStack() as stack:
            client=start_daemon(stack,str(binary),base/"home",os.environ)
            cli(client,project,"project","add")
            assert header(base/"home/ledger.db") == (HOME_ID, HOME_VERSION)
            schema(base/"home/ledger.db",HOME_TABLES)
            schema(project/".ori/ledger.db",PROJECT_TABLES)
            assert header(project/".ori/ledger.db")== (PROJECT_ID, PROJECT_VERSION)
    print("Verified native database schema, header rejection and WAL recovery.")
