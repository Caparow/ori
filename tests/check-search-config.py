"""Search mode, generation recovery and token validity across daemon restarts."""
from contextlib import ExitStack, closing
import json
import os
from pathlib import Path
import runpy
import sqlite3
import subprocess
import sys
import tempfile
from urllib.error import HTTPError
from urllib.request import Request, urlopen

support = runpy.run_path(str(Path(__file__).with_name("check-unified-search.py")))
start, Mcp, invoke, until = (support[name] for name in ("start", "Mcp", "invoke", "until"))


def settings(cli):
    with urlopen(f"http://127.0.0.1:{cli[2]}/admin/api/settings", timeout=10) as response:
        return json.load(response)


def check(binary, root):
    project = root / "project"
    project.mkdir()
    home = root / "home"
    marker = home / "search.meta"
    cache = home / "search/corpus.db"
    args = dict(text="phrase", mode="exact", limit=1)

    def query(mcp):
        return until(lambda: mcp.call("search_query", project, **args),
                     lambda page: not page["partial"] and page["next_cursor"])

    def verify_mode(enabled):
        with closing(sqlite3.connect(cache)) as db:
            names = {r[0] for r in db.execute("SELECT name FROM sqlite_schema")}
            assert {"query_versions","files_pending","files_linked","files_managed"} <= names
            assert "semantic_queue_format" not in names
            assert names.isdisjoint({"semantic_source_added", "semantic_source_changed"})
            for name in ("semantic_jobs", "embeddings", "graph_checkpoint", "vector_added",
                         "removed_embeddings", "embedding_model"):
                assert (name in names) == enabled, (name, enabled)
            assert db.execute("SELECT generation FROM cache_identity").fetchone()[0] == metadata()["generation"]

    def metadata():
        return json.loads(marker.read_text())

    def reject(*options):
        result = subprocess.run([binary, "--port", "0", "serve", *options],
                                env=dict(os.environ, ORI_HOME=str(home)), timeout=5,
                                text=True, capture_output=True)
        assert result.returncode and result.stderr, result

    reject("--search-vectors", "invalid")
    reject("--search-engine", "unknown")
    assert not home.exists()
    home.mkdir()
    lock = home / "daemon.lock"
    lock.symlink_to(root / "outside")
    try:
        reject()
    finally:
        assert not (root / "outside").exists(), "daemon followed a symlink and created its target"
    lock.unlink()
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        verify_mode(False)
        invoke(cli, project, "project", "add", "--key", "QA")
        mcp = Mcp(cli)
        mcp.add_task(project, "Test", "phrase phrase")
        page = query(mcp)
        hit = page["items"][0]["hit"]
        cursor = page["next_cursor"]
        error = mcp.call("search_query", project, text="phrase", mode="semantic",
                         error="invalid_argument")
        assert "--search-vectors usearch" in error["fix"], error
        command = subprocess.run([*cli, "search", "query", "phrase", "--mode", "semantic"],
                                 cwd=project, text=True, capture_output=True, timeout=10)
        assert command.returncode and "--search-vectors usearch" in command.stderr, command
        origin = f"http://127.0.0.1:{cli[2]}"
        request = Request(origin + "/admin/api/call/search_query",
                          data=json.dumps(dict(project=str(project), text="phrase", mode="semantic")).encode(),
                          headers={"Content-Type": "application/json", "Origin": origin})
        try:
            urlopen(request, timeout=10).close()
            raise AssertionError("disabled semantic search succeeded")
        except HTTPError as response:
            assert response.code == 400 and json.load(response) == error
        assert settings(cli) == {"semantic_search": False, "semantic_fix": error["fix"]}
        first = metadata()
        reject("--search-vectors", "usearch")
        assert metadata() == first
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ, "--search-engine", "sqlite", "--search-vectors", "off")
        assert metadata() == first
        mcp = Mcp(cli)
        assert mcp.call("search_read", project, hit=hit)["text"] == "phrase phrase"
        assert mcp.call("search_query", project, cursor=cursor, **args)["items"]

    for mode in ("usearch", "off"):
        with ExitStack() as stack:
            cli = start(stack, binary, home, dict(os.environ, ORI_MODEL_DIR=str(root / "missing")),
                        "--search-vectors", mode)
            mcp = Mcp(cli)
            verify_mode(mode == "usearch")
            assert settings(cli) == {"semantic_search": mode == "usearch",
                                     "semantic_fix": None if mode == "usearch" else error["fix"]}
            assert metadata()["generation"] != first["generation"]
            query(mcp)
            mcp.call("search_read", project, hit=hit, error="cursor_invalid")
            mcp.call("search_query", project, cursor=cursor, error="cursor_stale", **args)
            if mode == "usearch":
                page = until(lambda: mcp.call("search_query", project, text="phrase", mode="semantic"),
                             lambda value: value["coverage"][0]["semantic_error"])
                assert page["partial"]
    old = metadata()
    marker.write_text(json.dumps({**old, "generation":"a"*32}))
    with ExitStack() as stack:
        query(Mcp(start(stack, binary, home, os.environ)))
        assert metadata()["generation"] != old["generation"]
    for path in (marker, cache):
        old = metadata()
        path.unlink()
        with ExitStack() as stack:
            query(Mcp(start(stack, binary, home, os.environ)))
            assert metadata()["generation"] != old["generation"]
    current = metadata()
    for data in ("{", "{}", *(json.dumps({**current, field:value}) for field,value in
                               (("format", 0), ("format", 999), ("ori_version", "0.0.1"), ("ori_version", "999.0.0"), ("engine", "unknown")))):
        marker.write_text(data)
        reject()
        assert marker.read_text() == data
    marker.write_text(json.dumps(current))
    reject("--search-vectors", "invalid")
    reject("--search-engine", "unknown")
    assert metadata() == current
    protected = home / "search/text/ledger.db"
    protected.write_bytes(b"protected")
    reject("--search-vectors", "usearch")
    assert protected.read_bytes() == b"protected"
    protected.unlink()
    protected.symlink_to(home / "ledger.db")
    reject()
    assert protected.is_symlink()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        check(str(Path(sys.argv[1]).resolve()), Path(tmp).resolve())
