#!/usr/bin/env python3
"""Exercise import, upload, read and restore of a reproducible large ZIP on loopback."""
from contextlib import closing
import hashlib
import json
import os
from pathlib import Path
from support.static_snapshot import entry, write
import re
import sqlite3
import statistics
import subprocess
import signal
import sys
import tempfile
import threading
import time
import zipfile
import runpy

PS = "/bin/ps" if sys.platform == "darwin" else "ps"
SIZE = 431865141
CHUNK = 1024 * 1024
MARKER = b"ori-large-fixture-private-byte-sentinel-" + bytes(range(24))


def file_hash(path):
    h = hashlib.sha256()
    with path.open("rb") as reader:
        while piece := reader.read(CHUNK):
            h.update(piece)
    return h.hexdigest()


def create_zip(path):
    path.parent.mkdir(parents=True)
    name = "evidence.bin"
    remaining = SIZE - 22 - 30 - 46 - 2 * len(name)
    data = (MARKER * (CHUNK // len(MARKER) + 1))[:CHUNK]
    with zipfile.ZipFile(path, "w", zipfile.ZIP_STORED) as archive:
        with archive.open(name, "w") as entry:
            while remaining:
                count = min(remaining, CHUNK)
                entry.write(data[:count])
                remaining -= count
    assert path.stat().st_size == SIZE


def run(binary, directory):
    project = directory / "source"
    legacy = project / "snapshot/files/300.zip"
    create_zip(legacy)
    write(project / "snapshot", [entry("task","Store large evidence",desc="Retain the ZIP.")],
          [(legacy, "draft/p04-e2e/300.zip", "task")])
    expected = file_hash(legacy)
    home = directory / "home"
    env = dict(os.environ, ORI_HOME=str(home))
    daemon = subprocess.Popen([binary, "--port", "0", "serve"], stderr=subprocess.PIPE, text=True, env=env)
    stop = threading.Event()
    rss = []
    sample_errors = []
    def sample():
        while not stop.wait(.3):
            try:
                result = subprocess.run([PS,"-o","rss=","-p",str(daemon.pid)],text=True,capture_output=True)
                if result.returncode == 0:rss.append(int(result.stdout))
                elif daemon.poll() is None:raise AssertionError(result)
            except Exception as error:
                sample_errors.append(error);return
    worker = threading.Thread(target=sample)
    worker.start()
    try:
        line = daemon.stderr.readline(); port = re.search(r"127\.0\.0\.1:(\d+)/",line)[1]
        base = [binary, "--port", port]
        def call(cwd,*args):
            result=subprocess.run(base+list(args),cwd=cwd,text=True,capture_output=True,env=env)
            assert result.returncode==0,(args,result.stderr,result.stdout)
            return result.stdout
        times = {}
        def timed(key, fn):
            start=time.monotonic()
            result=fn()
            times[key]=round(time.monotonic()-start,3)
            print(key,times[key],flush=True)
            return result
        call(project,"project","add")
        timed("import_seconds",lambda:call(project,"project","import","snapshot"))
        logical = "draft/p04-e2e/300.zip"
        tasks = json.loads(call(project, "task", "list", "--root", "--json"))["items"]
        owner, = [row["id"] for row in tasks if row["title"] == "Store large evidence"]
        listing = json.loads(call(project, "artifact", "list", "--task", owner, "--direct", "--json"))
        assert any(item["name"] == logical and item["sha256"] == expected for item in listing["items"])
        imported = json.loads(call(project, "artifact", "read", logical, "--task", owner, "--offset", "0", "--length", "16", "--json"))
        assert imported["sha256"] == expected and imported["size"] == SIZE
        receipt=json.loads(timed("upload_seconds",lambda:call(project,"artifact","add","--name","evidence",str(legacy),"--json")))
        assert receipt["size"]==SIZE and receipt["sha256"]==expected
        assert file_hash(Path(receipt["path"]))==expected
        saved=directory/"retrieved.zip"
        timed("range_download_seconds",lambda:call(project,"artifact","save","--name","evidence","-o",str(saved)))
        assert file_hash(saved)==expected
        for dbfile in [project/".ori/ledger.db",home/"ledger.db"]:
            candidates=[dbfile,Path(str(dbfile)+"-wal")]
            for path in candidates:
                if path.exists():
                    with path.open("rb") as f:
                        previous=b""
                        while block:=f.read(CHUNK):
                            assert MARKER not in previous+block,path
                            previous=block[-len(MARKER):]
        uri=(project/".ori/ledger.db").as_uri()+"?mode=ro"
        task=json.loads(call(project,"task","add","--type","task","--title","Measure updates","--desc",
                             "Measure a durable update","--author","writer","--session","artifact","--json"))
        observed,completed=[],[]
        with closing(sqlite3.connect(uri,uri=True)) as db:
            for i in range(12):
                key=f"duration-{i}"
                start=time.monotonic_ns()
                p=subprocess.Popen(base+["task","update",task["id"],"--next",key,"--request-key",key],
                                   cwd=project,stdout=subprocess.PIPE,stderr=subprocess.PIPE)
                while not db.execute("SELECT 1 FROM native_receipts WHERE key=?",(key,)).fetchone():
                    if p.poll() is not None and p.returncode:
                        raise AssertionError(p.communicate())
                    time.sleep(.00025)
                observed.append((time.monotonic_ns()-start)/1e6)
                _,error=p.communicate(timeout=30);assert p.returncode==0,error
                completed.append((time.monotonic_ns()-start)/1e6)
        relocated=directory/"relocated"
        backup=runpy.run_path(str(Path(__file__).with_name("check-backup-restore.py")))
        timed("backup_seconds",lambda:backup["copy_snapshot"](project,relocated))
        timed("restore_register_seconds",lambda:call(relocated,"project", "add"))
        restored=json.loads(call(relocated,"artifact","show","--name","evidence","--json"))
        assert Path(restored["path"]).is_relative_to(relocated) and file_hash(Path(restored["path"]))==expected
        assert not sample_errors and rss,("The daemon's memory was not sampled",sample_errors)
        print(json.dumps(dict(size=SIZE,sha256=expected,peak_daemon_rss_kib=max(rss),
                              cli_to_visible_commit_ms_median=round(statistics.median(observed),3),
                              cli_round_trip_ms_median=round(statistics.median(completed),3),**times),indent=2),flush=True)
    finally:
        stop.set();worker.join();daemon.send_signal(signal.SIGINT);daemon.wait(timeout=15)


if __name__=="__main__":
    with tempfile.TemporaryDirectory(prefix="ori-large-") as tmp:
        run(str(Path(sys.argv[1]).resolve(strict=True)),Path(tmp).resolve())
