"""Exercise the shared corpus through the public CLI and MCP, including out-of-band file changes."""
from contextlib import ExitStack, closing
from pathlib import Path
import json
from hashlib import sha256
import shutil
import sqlite3
import sys
import tempfile

from support.registration import pause_rename, wait_until
from support.paging import Pages
from support.search import until
from support.daemon import start_daemon as start
from support.harness import Mcp, mcp_content, invoke


def check(binary, root):
    first, second = root / "first", root / "second"
    first.mkdir()
    second.mkdir()
    line_marker = "LineCounterMarker"
    report_text = "Heading\n続き\n" + (line_marker + " " + line_marker + "\n") * 4
    spool = sha256(report_text.encode()).hexdigest() + ".txt"
    arm, entered, release, env = pause_rename(root, spool, source=Path(__file__).parent / "support/pause-search.c")
    with ExitStack() as stack:
        cli = start(stack, binary, root / "home", env, "--search-vectors", "usearch")
        stack.callback(release.touch)
        mcp = Mcp(cli)
        for project in (first, second):
            invoke(cli, project, "project","add", "--key", "SYNC")
            task_id = mcp.call("task_add",project,type="task",title="Transfers",desc="Investigate faults",author={"kind":"owner"})["id"]
        question = mcp.call("task_add", first, type="decision", parent=task_id, author={"kind":"agent","agent":"fixture","session":"setup"}, title="What did the peer return?")
        mcp.call("task_answer", first, task=question["id"], answer="ECONNRESET", author={"kind":"owner"}, reason="trace")
        repeated = mcp.call("task_add", first, type="decision",title="Shared prompt Unicode π",parent=task_id,
                            options=["Same occurrence","Same occurrence"], author={"kind":"owner"})
        assert repeated["type"] == "decision"
        mcp.call("task_log", second, author={"kind":"owner"}, task=task_id, text="Received ECONNRESET from the peer.")
        report = second / "trace.txt"
        report.write_text("Context line\n" * 82 + "Peer log: ECONNRESET\n")
        mcp.call("artifact_link", second, author={"kind":"owner"}, task=task_id, name="peer-trace", location=str(report))

        def search(**args):
            args.setdefault("verbose", True)
            raw = mcp.send("tools/call", {"name": "search_query", "arguments": args})
            assert not raw.get("isError"), raw
            return raw["structuredContent"]

        questions = until(lambda:search(text="Shared prompt Unicode π",project=str(first),task=repeated["id"],mode="exact"),
                          lambda page:page["items"] and not page["partial"])
        assert [h["source_label"] for h in questions["items"]] == ["Question"], questions
        options = search(text="Same occurrence",project=str(first),task=repeated["id"],mode="exact")["items"]
        assert [h["source_label"] for h in options] == ["Option","Option"]
        assert options[0]["start_byte"] == options[1]["start_byte"] == 0
        assert options[0]["hit"] != options[1]["hit"]
        pinned=questions["items"][0]
        mcp.call("task_update",first,author={"kind":"owner"}, task=repeated["id"],title="Updated Unicode question")
        until(lambda:search(text="Updated Unicode question",project=str(first),mode="exact")["items"],bool)
        mcp.call("search_read",first,hit=pinned["hit"],error="conflict")
        marker = "excerpthit"
        mcp.call("flow_start", first, task=task_id, author={"kind":"owner"})
        bounded = "developer’s " + "z "*31 + marker + " " + "renée "*41
        mcp.call("task_note", first, task=task_id, author={"kind":"owner"}, text=bounded)
        cut = until(lambda:search(text=marker,project=str(first),mode="exact")["items"], bool)[0]
        assert cut["source_label"] == "Note" and cut["snippet"] == bounded[bounded.index(marker)-32:bounded.index(marker)+len(marker)+32], cut
        assert cut["snippet_truncated_start"] and cut["snippet_truncated_end"], cut
        assert cut["flow_state"] == "running" and cut["wait_key"] is None, cut
        h, = cut["highlights"]
        assert cut["snippet"].encode()[h["start_byte"]:h["end_byte"]].decode() == marker
        raw=mcp.call("search_read",first,hit=cut["hit"],offset=cut["start_byte"])
        assert raw["text"].startswith(marker)
        phrase = "Required Grüße δ proof"
        mcp.call("task_note", first, task=task_id, author={"kind":"owner"}, text=phrase)
        assert [r["id"] for r in mcp.call("task_list",first,text="Grüße δ")["items"]] == [task_id]
        for field in ("title","desc"):
            assert not mcp.call("task_list",first,**{field:"Grüße"})["items"]
        assert [r["id"] for r in mcp.call("task_list",first,text="Grüße δ")["items"]] == [task_id]
        global_work = mcp.send("tools/call", {"name":"task_list", "arguments":{"all":True,"text":"Grüße δ"}})
        assert [(r["project"],r["id"]) for r in global_work["structuredContent"]["items"]] == [(str(first), task_id)]
        def notes(scope):
            return search(text="Grüße δ", mode="exact", **scope)["items"]
        for scope in ({"all":True},{"project":str(first),"task":task_id}):
            hits = until(lambda:notes(scope),lambda rows:any(h["source_kind"]=="entry" for h in rows))
            hit, = [h for h in hits if h["source_kind"]=="entry"]
            assert hit["ancestors"] == [] and hit["ancestors_omitted"] == 0
            assert hit["source_label"] == "Note" and hit["snippet"] == phrase, hit
            assert hit["project"] == str(first) and hit["task_id"] == task_id
        read_args = {"hit":hit["hit"]}
        read_args["offset"] = hit["start_byte"]
        slice_ = mcp.call("search_read",first,**read_args)
        assert slice_["text"].startswith("Grüße δ")
        mcp.call("task_note",first,task=task_id,author={"kind":"owner"},text="Next gate")
        stale = mcp.send("tools/call", {"name":"search_read", "arguments":{"project":str(first), **read_args}})
        assert stale.get("isError") and mcp_content(stale)["code"] == "conflict", stale
        assert not notes({"project":str(second)})

        def workspace():
            return search(text="ECONNRESET", mode="exact", all=True)
        result = until(workspace, lambda r: len(r["items"]) == 3 and not r["partial"])
        word_queries = [{"project":str(first)}, {"project":str(second)}, {"all":True}]
        counts = [search(text="ECONNRESET", mode="words", **scope)["lexical_matches"] for scope in word_queries]
        assert counts[0] > 0 and counts[1] > 0 and counts[0] + counts[1] == counts[2], counts
        assert {r["source_kind"] for r in result["items"]} == {"decision", "log", "file"}
        assert {r["source_label"] for r in result["items"]} == {"Answer","Log","File"}, result["items"]
        file = next(r for r in result["items"] if r["source_kind"] == "file")
        decision_hit = next(r for r in result["items"] if r["source_kind"] == "decision")
        assert decision_hit["ancestors"] == [{"id":task_id, "title":"Transfers"}]
        assert "ancestors" not in file and "ancestors_omitted" not in file
        assert file["line"] == 83 and file["task_id"] == task_id and file["project"] == str(second)
        assert file["task_title"] == "Transfers" and file["task_status"] == "planned", file
        assert file["flow_state"] is None and file["wait_key"] is None, file
        mcp.call("artifact_link", second, author={"kind":"owner"}, name="workspacehandbook", location="https://example.org/workspacehandbook")
        project_hits = until(lambda: search(text="workspacehandbook", mode="exact", project=str(second))["items"], bool)
        assert all(hit["project"] == str(second) and hit["task_id"] is None
                   and hit["flow_state"] is None and hit["wait_key"] is None
                   and hit["task_title"] is None and hit["task_status"] is None for hit in project_hits), project_hits
        assert report.read_bytes()[file["start_byte"]:file["end_byte"]] == b"ECONNRESET"
        assert json.loads(invoke(cli, first, "search", "query","ECONNRESET","--json", "--verbose", "--mode", "exact"))["items"][0]["source_kind"] == "decision"
        curs = until(lambda: search(text="ECONNRESET", mode="exact", all=True, limit=1), lambda r: not r["partial"])
        seen = []
        pages_seen = Pages(len(result["items"]))
        while True:
            pages_seen.accept(curs["items"], curs["next_cursor"])
            seen.extend(r["source_id"] for r in curs["items"])
            if not curs["next_cursor"]:
                break
            curs = search(text="ECONNRESET", mode="exact", all=True, limit=1, cursor=curs["next_cursor"])
        assert seen == [r["source_id"] for r in result["items"]]
        for invalid in ({"text":"x"}, {"text":"x","project":str(first),"all":True}, {"text":"(","mode":"regex","all":True}):
            assert mcp.send("tools/call",{"name":"search_query","arguments":invalid}).get("isError")
        stem="Ž".encode()*524285
        report.write_bytes(stem + b" mixedMARK\nNEXT end")
        def page(text, mode):
            return search(text=text,mode=mode,project=str(second),task=task_id)
        literal = until(lambda:page("edMARK\nNEXT","exact"),lambda r:len(r["items"])==1 and not r["partial"])
        regex = until(lambda: page(r"edMARK\s+NEXT", "regex"), lambda r: r["items"] and not r["partial"])
        assert regex["items"][0]["start_byte"] == literal["items"][0]["start_byte"] > 1_000_000
        assert literal["items"][0]["source_id"] == file["source_id"]
        report.write_text(report_text)
        def line_page(mode, **args):
            return search(text=line_marker, mode=mode, project=str(second), limit=3, **args)
        for mode in ("exact", "regex"):
            # Indexing still in progress would make the cursors of this walk stale.
            batch = until(lambda: line_page(mode), lambda r: len(r["items"]) == 3 and not r["partial"])
            pages_seen = Pages(8)
            lines = []
            while True:
                pages_seen.accept(batch["items"], batch["next_cursor"])
                for hit in batch["items"]:
                    highlight, = hit["highlights"]
                    snippet = hit["snippet"].encode()
                    assert snippet[highlight["start_byte"]:highlight["end_byte"]] == line_marker.encode()
                    lines.append(hit["line"])
                if not batch["next_cursor"]:
                    break
                batch = line_page(mode, cursor=batch["next_cursor"])
            assert lines == [3, 3, 4, 4, 5, 5, 6, 6], (mode,lines)
        assert len(workspace()["items"]) == 2
        gone = second / "gone.txt"
        gone.write_text("Temporary")
        mcp.call("artifact_link", second, author={"kind":"owner"}, task=task_id, name="unavailable", location=str(gone))
        gone.unlink()
        missing = until(lambda: line_page("exact", verbose=True),
                        lambda r: r["coverage"][0]["states"].get("missing") == 1 and not r["partial"])
        assert missing["coverage"][0]["unavailable_count"] == 1
        for narrowing in ({"type": ["decision"]}, {"status": ["closed"]}, {"type": ["task"], "status": ["in-progress"]}):
            narrowed = line_page("exact", **narrowing)
            assert narrowed["unavailable_count"] == 1 and narrowed["coverage"][0]["unavailable_count"] == 1, (narrowing, narrowed)
        third = root / "third"
        third.mkdir()
        invoke(cli, third, "project", "add", "--key", "THIRD")
        shutil.rmtree(third)
        everywhere = search(text=line_marker, mode="exact", all=True)
        by_project = {row["project"]: row for row in everywhere["coverage"]}
        assert everywhere["partial"] and everywhere["unavailable_count"] == 2, everywhere
        assert by_project[str(third)]["unavailable_count"] == 1 and by_project[str(second)]["unavailable_count"] == 1, by_project
        filtered = search(text=line_marker, mode="exact", all=True, type=["decision"])
        assert filtered["unavailable_count"] == 2, filtered
        # Whole-word search returns one hit per passage, even with repeated occurrences.
        for index in range(4):
            mcp.call("task_note", second, task=task_id, author={"kind":"owner"}, text=f"{line_marker} {index}")
        until(lambda: line_page("words"), lambda r: r["lexical_matches"] == 5 and not r["partial"])
        lexical = ("exact", "regex", "ranked", "words")
        pages = {mode: line_page(mode)["next_cursor"] for mode in lexical}
        def clocks():
            with closing(sqlite3.connect(root/"home/search/corpus.db")) as db:
                return db.execute("SELECT exact,vectors FROM query_versions WHERE project=?",
                                  (str(second),)).fetchone()
        ready = until(lambda: line_page("semantic"), lambda r: not r["partial"])
        pages["semantic"] = ready["next_cursor"]
        before = clocks()
        edit = "Unrelated project edit"
        mcp.call("task_note", first, task=task_id, author={"kind":"owner"}, text=edit)
        until(lambda: search(text=edit, mode="exact", project=str(first)),
              lambda r: r["items"] and not r["partial"])
        until(lambda: search(text=edit, mode="semantic", project=str(first)), lambda r: not r["partial"])
        assert before == clocks(), (before,clocks())
        for mode, cursor in pages.items():
            assert cursor and line_page(mode, cursor=cursor)["items"]

        def stale(mode):
            response=mcp.send("tools/call",{"name":"search_query","arguments":{
                "project":str(second),"text":line_marker,"mode":mode,"limit":3,"cursor":pages[mode],"verbose":True}})
            assert response.get("isError") and mcp_content(response)["code"] == "cursor_stale",response
        # Rebuild a single passage from unchanged text using the live embedding worker.
        with closing(sqlite3.connect(root/"home/search/corpus.db")) as db:
            source_id = file["source_id"]
            arm.touch()
            with db:
                db.execute("DELETE FROM embeddings WHERE source_id=?", (source_id,))
                db.execute("INSERT INTO semantic_jobs(source_id) VALUES(?)", (source_id,))
            wait_until(entered.exists, "embedding worker did not read the queued passage")
            assert db.execute("SELECT 1 FROM semantic_jobs WHERE source_id=?", (source_id,)).fetchone()
            assert not db.execute("SELECT 1 FROM embeddings WHERE source_id=?", (source_id,)).fetchone()
            partial = line_page("semantic")
            assert partial["partial"], partial
            pages["semantic"] = partial["next_cursor"]
            assert pages["semantic"] and line_page("semantic", cursor=pages["semantic"])["items"]
            for mode in lexical:
                continued = line_page(mode, cursor=pages[mode])
                assert continued["items"] and not continued["partial"], continued
            release.touch()
            until(clocks,lambda version:version[1] > before[1])
            assert not db.execute("SELECT 1 FROM semantic_jobs WHERE source_id=?", (source_id,)).fetchone()
            assert db.execute("SELECT 1 FROM embeddings WHERE source_id=?", (source_id,)).fetchone()
        assert clocks()[0] == before[0]
        stale("semantic")
        for mode in lexical:
            assert line_page(mode, cursor=pages[mode])["items"]
        report.write_text("Changed source\n")
        until(lambda: page("Changed source","exact"),lambda r:len(r["items"])==1 and not r["partial"])
        until(lambda: line_page("words"), lambda r: r["lexical_matches"] == 4 and not r["partial"])
        assert line_page("words")["lexical_matches"] == 4
        for mode in lexical:
            stale(mode)
        print("cross-project search, scoped results, pagination, provenance and file reconciliation passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ori-unified-search-") as directory:
        check(str(Path(sys.argv[1]).resolve()), Path(directory).resolve())
