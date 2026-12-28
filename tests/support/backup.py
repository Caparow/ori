"""Snapshot private test databases and their referenced managed evidence."""
from contextlib import closing
import hashlib
from pathlib import Path
import re
import sqlite3


def backup(source, destination):
    with closing(sqlite3.connect(source)) as src, closing(sqlite3.connect(destination)) as dst:
        src.backup(dst)


def copy_snapshot(project, relocated):
    """The isolated fixture has one client and no concurrent writers or reclamation."""
    source = project / ".ori"
    target = relocated / ".ori"
    target.mkdir(parents=True)
    uri = (source / "ledger.db").as_uri() + "?mode=ro"
    with closing(sqlite3.connect(uri, uri=True)) as live:
        with closing(sqlite3.connect(target / "ledger.db")) as snapshot:
            live.backup(snapshot, pages=64)
            assert snapshot.execute("PRAGMA quick_check").fetchone() == ("ok",)
            rows = snapshot.execute(
                "SELECT DISTINCT location,size,sha256 FROM artifact_versions WHERE source='stored'"
            )
            copied = set()
            for relative, size, expected_digest in rows:
                parts = Path(relative).parts
                assert len(parts) == 3 and parts[0] == "storage" and parts[1] == expected_digest
                assert parts[2] not in (".", "..") and re.fullmatch(r"[a-f0-9]{64}", expected_digest)
                current = source
                for part in parts:
                    current = current / part
                    assert not current.is_symlink(), current
                destination = target / relative
                destination.parent.mkdir(parents=True, exist_ok=True)
                hasher = hashlib.sha256()
                with current.open("rb") as reader, destination.open("xb") as writer:
                    while block := reader.read(64 * 1024):
                        writer.write(block)
                        hasher.update(block)
                    assert writer.tell() == size
                assert hasher.hexdigest() == expected_digest
                copied.add(relative)
    return copied
