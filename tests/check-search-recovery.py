"""Ranked and literal searches against isolated restored and adopted project ledgers."""
import argparse
from contextlib import ExitStack, closing
from hashlib import sha256
import json
import os
from pathlib import Path
from support.static_snapshot import entry, write
import runpy
import sqlite3
import tempfile
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading


def import_files(cli, project):
    files = project / "snapshot/files"
    if files.exists():
        write(files.parent, [], [(path,str(path.relative_to(files)),None)
                                 for path in files.rglob("*") if path.is_file()])
        call(cli,project,"project","import",files.parent)

helpers = runpy.run_path(str(Path(__file__).with_name("check-decisions.py")))
start, call, Mcp = (helpers[key] for key in ("start", "invoke", "Mcp"))


def copy_database(source, dest):
    with closing(sqlite3.connect(source)) as reader, closing(sqlite3.connect(dest)) as writer:
        reader.backup(writer)


def write_note(cli,project,old,new):
    m=Mcp(cli)
    if old is None:
        m.call("task_add",project,type="task",title="Fixture",desc=new,author={"kind":"owner"})
    else:
        task,=m.call("task_list",project)["items"]
        m.call("task_update",project,author={"kind":"owner"}, task=task["id"],desc=new)

def ranked(cli,project,query,mode="words"):
    deadline=time.monotonic()+30
    while True:
        result=json.loads(call(cli,project,"search","query",query,"--mode",mode,"--verbose","--json"))
        coverage=result["coverage"][0]
        if coverage["state"]=="ready" and not result["partial"]:
            checked=Mcp(cli).call("search_query",project,text=query,mode=mode,verbose=True)
            if checked==result: return result
        assert time.monotonic()<deadline,result
        time.sleep(.1)

def restore(binary, tmp, greater):
    home, project = tmp / "home", tmp / "project"
    project.mkdir()
    db = project / ".ori" / "ledger.db"
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        call(cli, project, "project","add")
        import_files(cli,project)
        write_note(cli, project, None, "originalterm")
        copy_database(db, tmp / "backup")
        write_note(cli, project, "originalterm", "abandonedterm")
        abandoned = ranked(cli, project, "abandonedterm")
        assert abandoned["items"][0]["source_kind"] == "entry"
        previous_generation = abandoned["coverage"][0]["generation"]
    copy_database(tmp / "backup", db)
    with ExitStack() as stack:
        cli = start(stack, binary, home, os.environ)
        call(cli, project, "project","add")
        import_files(cli,project)
        write_note(cli, project, "originalterm", "restoredterm")
        if greater:
            Mcp(cli).call("task_add",project,type="task",title="Later",author={"kind":"owner"})
        restored = ranked(cli, project, "restoredterm")
        assert restored["coverage"][0]["generation"] == previous_generation + int(greater)
        assert any(hit["source_kind"] == "entry" for hit in restored["items"]), restored
        literal = json.loads(call(cli, project, "search","query","restoredterm","--json", "--verbose", "--mode", "exact"))
        assert any(hit["source_kind"] == "entry" for hit in literal["items"]), literal
        assert not ranked(cli, project, "abandonedterm")["items"]


def mixed(binary, tmp):
    project = tmp / "project"
    agents = project / "snapshot/files"
    (agents / "attachments").mkdir(parents=True)
    (agents / "signal.md").write_text("cobaltmarble\n")
    (agents / "attachments" / "external.md").write_bytes(b"misleadingterm\n" * 5000 + b"caf\xe9")
    with ExitStack() as stack:
        cli = start(stack, binary, tmp / "home", os.environ)
        call(cli, project, "project","add")
        import_files(cli,project)
        result=ranked(cli,project,"cobaltmarble")
        assert result["items"][0]["label"]=="signal.md" and not result["partial"],result
        assert result["coverage"][0]["unavailable_count"]==1,result
        exact=json.loads(call(cli,project,"search","query","cobaltmarble","--json","--verbose","--mode","exact"))
        assert exact["items"][0]["label"]=="signal.md" and exact["items"][0]["line"]==1
        assert exact["coverage"][0]["unavailable_count"]==1
        assert not ranked(cli, project, "misleadingterm")["items"]


def boundary(binary, tmp):
    project = tmp / "project"
    agents = project / "snapshot/files"
    (agents / "attachments").mkdir(parents=True)
    needle = "rhododendron"
    prefix = " \n" + " " * (65536 - 7)
    path = "attachments/boundary.md"
    (agents / path).write_text(prefix + needle + " ordinaryword\n")
    (agents / "punctuation.md").write_text("!?※" * 25000)
    with ExitStack() as stack:
        cli = start(stack, binary, tmp / "home", os.environ)
        call(cli, project, "project","add")
        import_files(cli,project)
        exact = ranked(cli,project,needle,"exact")["items"]
        assert exact[0]["label"] == path and exact[0]["start_byte"] == len(prefix)
        hits = ranked(cli, project, needle)["items"]
        assert any(h["label"] == path and needle in h["snippet"] and h["line"] == 2 for h in hits), hits
        mcp = Mcp(cli)
        refused = mcp.send("tools/call", {"name": "search_query", "arguments": {
            "project": str(project), "text": "!?※", "mode": "words"}})
        assert refused.get("isError"), refused
        assert ranked(cli, project, "ordinaryword")["items"]
        other = tmp / "other"
        other.mkdir()
        call(cli, other, "project","add")
        assert not ranked(cli, other, needle)["items"]


def hybrid(binary,tmp):
    home,project=tmp/"home",tmp/"project"
    directory=project/"snapshot/files/attachments"
    directory.mkdir(parents=True)
    (directory/"chosen.md").write_text("Restore interrupted transfers when the laptop wakes up.")
    (directory/"timer.md").write_text("Restart the kitchen timer after every alarm.")
    # A network-backed model configuration left by an earlier version must never receive requests.
    calls=[]
    class Canary(BaseHTTPRequestHandler):
        def do_POST(self):
            calls.append(self.path);self.send_response(500);self.end_headers()
        def log_message(self,*args): pass
    with ExitStack() as stack:
        server=stack.enter_context(ThreadingHTTPServer(("127.0.0.1",0),Canary))
        thread=threading.Thread(target=server.serve_forever);thread.start()
        stack.callback(thread.join);stack.callback(server.shutdown)
        home.mkdir()
        (home/"search-defaults.json").write_text(json.dumps({"embedding":{"operationUrl":f"http://127.0.0.1:{server.server_port}/embeddings"}}))
        cli=start(stack,binary,home,os.environ,"--search-vectors","usearch")
        call(cli,project,"project","add")
        import_files(cli,project)
        result=ranked(cli,project,"Restart downloads after notebook sleep","semantic")
        assert not result["partial"] and result["items"][0]["label"]=="attachments/chosen.md",result
        other=tmp/"paraphrase"
        only=other/"snapshot/files/attachments/chosen.md"
        only.parent.mkdir(parents=True)
        only.write_text("Restore interrupted transfers when the laptop wakes up.")
        call(cli,other,"project","add")
        import_files(cli,other)
        mcp=Mcp(cli)
        deadline=time.monotonic()+15
        def query(text,verbose=True):
            return mcp.call("search_query",other,text=text,mode="semantic",verbose=verbose)
        while True:
            positive=query("Restart downloads after notebook sleep")
            if not positive["partial"]:
                break
            assert time.monotonic()<deadline,positive
            time.sleep(.1)
        assert positive["lexical_matches"]==0 and positive["items"][0]["label"]=="attachments/chosen.md",positive
        assert positive["items"][0]["semantic_only"]
        assert not mcp.call("search_query",other,text="Restart downloads after notebook sleep")["items"]
        for noise in ("zebra quantum lattice","orchid photosynthesis","humpback migration","seismic tremor"):
            negative=query(noise)
            assert negative["items"]==[] and negative["lexical_matches"]==0,negative
            compact=query(noise,verbose=False)
            assert not compact["items"] and len(json.dumps(compact).encode())<1024,compact
        assert not calls,calls

if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("binary")
    cases = {"same": lambda b, t: restore(b, t, False), "greater": lambda b, t: restore(b, t, True),
             "mixed": mixed, "boundary": boundary, "hybrid": hybrid}
    parser.add_argument("--case", choices=cases)
    args = parser.parse_args()
    for name in [args.case] if args.case else cases:
        with tempfile.TemporaryDirectory(prefix="ori-search-") as directory:
            cases[name](str(Path(args.binary).resolve()), Path(directory).resolve())
            print(f"{name} passed", flush=True)
