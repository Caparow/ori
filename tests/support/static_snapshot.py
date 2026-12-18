"""Build version 1 snapshots in isolated fixtures."""
from hashlib import sha256
import json


def entry(local, title, **fields):
    return {"record": "entry", "id": local, "type": "task", "status": "planned",
            "title": title, "author": {"kind": "owner"}, **fields}


def write(directory, rows, files=()):
    directory.mkdir(parents=True, exist_ok=True)
    manifest = directory / "snapshot.jsonl"
    with manifest.open("w", encoding="utf-8") as out:
        for row in [{"version": 1}, *rows]:
            print(json.dumps(row, ensure_ascii=False), file=out)
        for index, (path, name, owner) in enumerate(files):
            h = sha256()
            with path.open("rb") as data:
                while part := data.read(256 * 1024):
                    h.update(part)
            item = dict(record="artifact", id=f"proof-{index}", name=name,
                        path=str(path.relative_to(directory)), size=path.stat().st_size,
                        sha256=h.hexdigest(), author={"kind": "owner"})
            if owner is not None:
                item["owner"] = owner
            print(json.dumps(item), file=out)
    return directory
