"""Check private native registration and recovery with a private daemon and Git repository."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import ExitStack, closing
import fcntl
import os
from pathlib import Path
import runpy
import sqlite3
import subprocess
import sys
import tempfile

support = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
binary = str(Path(sys.argv[1]).resolve(strict=True))


def registration(home, project):
    with closing(sqlite3.connect((home / "ledger.db").as_uri() + "?mode=ro", uri=True)) as db:
        row = db.execute("SELECT generation,identity FROM projects JOIN project_files USING(project) "
                         "WHERE project=?", (str(project),)).fetchone()
        assert row and row[0] > 0 and row[1], row
        return row


def replaced_root(root, api):
    project = root / "locked"
    project.mkdir()
    moved = root / "moved"
    with ThreadPoolExecutor(1) as pool, ExitStack() as stack:
        def hold():
            fd = os.open(project, os.O_RDONLY | os.O_DIRECTORY)
            stack.callback(os.close, fd)
            fcntl.flock(fd, fcntl.LOCK_EX)
            return fd
        original = hold()
        pending = pool.submit(api.call, "project_add", project, error="conflict")
        try:
            pending.result(timeout=0.35)
        except TimeoutError:
            pass
        else:
            raise AssertionError("registration did not wait for the project lock")
        project.rename(moved)
        project.mkdir()
        hold()
        fcntl.flock(original, fcntl.LOCK_UN)
        error = pending.result(timeout=5)
        assert "changed" in error["message"], error
        assert not (project / ".ori").exists() and not (moved / ".ori").exists()
        assert str(project) not in api.send("tools/call", {"name":"project_list","arguments":{}})["structuredContent"]["projects"]


def check(root):
    home = root / "home"
    project = root / "project"
    project.mkdir()
    subprocess.run(["git", "init", "--quiet"], cwd=project, check=True)
    legacy = project / "agents"
    (legacy / "ledger").mkdir(parents=True)
    (legacy / "tasks.md").write_bytes(b"# Active tasks\n")
    (legacy / "ledger/tasks.md").write_bytes(b"\xff")
    (legacy / "proof").symlink_to("missing")
    (project / "ledger.db").write_bytes(b"unrelated")
    base = project / ".ori"
    ignore = base / ".gitignore"
    database = base / "ledger.db"
    for restart in range(2):
        with ExitStack() as stack:
            cli = support["start"](stack, binary, home, os.environ)
            api = support["Mcp"](cli)
            if not restart:
                replaced_root(root, api)
                api.call("project_add", home, error="invalid_argument")
                for entry in ("symlink", "directory", "contents", "hardlink"):
                    blocked = root / entry
                    folder = blocked / ".ori"
                    folder.mkdir(parents=True)
                    path = folder / ".gitignore"
                    if entry == "symlink":
                        path.symlink_to("missing")
                    elif entry == "directory":
                        path.mkdir()
                    elif entry == "hardlink":
                        owner = root / "owner-ignore"
                        owner.write_bytes(b"*\n")
                        os.link(owner, path)
                    else:
                        path.write_bytes(b"owner\n")
                    before = path.lstat()
                    api.call("project_add", blocked, error="conflict")
                    assert path.lstat().st_ino == before.st_ino and not (folder / "ledger.db").exists()
                redirected = root / "redirected"
                redirected.mkdir()
                (redirected / ".ori").symlink_to(legacy, target_is_directory=True)
                api.call("project_add", redirected, error="invalid_argument")
                assert not (legacy / "ledger.db").exists()
            with ThreadPoolExecutor(2) as pool:
                add = pool.submit(support["invoke"], cli, project, "project", "add")
                api.call("project_add", project)
                add.result()
            assert database.is_file() and ignore.read_bytes() == b"*\n"
            assert not api.call("task_list", project)["items"]
            assert not api.call("artifact_list", project)["items"]
            assert (legacy / "tasks.md").read_bytes() == b"# Active tasks\n"
            assert (legacy / "ledger/tasks.md").read_bytes() == b"\xff"
            assert (legacy / "proof").is_symlink()
            assert (project / "ledger.db").read_bytes() == b"unrelated"
            current = registration(home, project)
            if restart:
                assert current == initial
            else:
                initial = current
                ignore.rename(root / "original")
                api.call("project_add", project)
                assert ignore.read_bytes() == b"*\n"
                ignore.write_bytes(b"owner\n")
                api.call("project_add", project, error="conflict")
                assert ignore.read_bytes() == b"owner\n"
                ignore.rename(root / "owner")
                ignore.symlink_to(root / "original")
                api.call("project_add", project, error="conflict")
                assert ignore.is_symlink()
                ignore.rename(root / "link")
                support["invoke"](cli, project, "project", "add")
            paths = [".ori/" + name for name in (".gitignore", "ledger.db", "ledger.meta",
                     "ledger.db-wal", "ledger.db-shm", "storage/abc/file", "storage/.staging/upload")]
            ignored = subprocess.check_output(["git", "check-ignore", "--no-index", *paths],
                                              text=True, cwd=project).splitlines()
            assert ignored == paths, ignored
    for path in (base, database):
        saved = root / "saved"
        path.rename(saved)
        for _ in range(2):
            with ExitStack() as stack:
                cli = support["start"](stack, binary, home, os.environ)
                api = support["Mcp"](cli)
                error = api.call("project_add", project, error="project_unavailable")
                assert ".ori/" in error["fix"] and "restore" in error["fix"].lower(), error
                result = subprocess.run([*cli, "project", "add"], cwd=project, text=True,
                                        capture_output=True, timeout=15)
                assert result.returncode and error["fix"] in result.stderr, result
                assert not path.exists() and registration(home, project) == initial
        saved.rename(path)
        with ExitStack() as stack:
            cli = support["start"](stack, binary, home, os.environ)
            support["invoke"](cli, project, "project", "add")
            assert registration(home, project) == initial


with tempfile.TemporaryDirectory() as temp:
    check(Path(temp).resolve())
print("Private registration, ignore rules and missing database recovery passed.")
