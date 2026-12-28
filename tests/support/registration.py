"""Coordinate private daemon registration and filesystem publication checks."""
import os
from pathlib import Path
import subprocess
import sys
import time


def wait_until(check, description):
    deadline = time.monotonic() + 15
    while not check():
        if time.monotonic() >= deadline:
            raise AssertionError(description)
        time.sleep(0.02)


def interpose(tmp, source):
    dynamic = tmp / ("pause.dylib" if sys.platform == "darwin" else "pause.so")
    compiler = ["cc", "-std=c11", "-O2"]
    if sys.platform == "darwin":
        compiler.append("-dynamiclib")
    else:
        compiler.extend(["-shared", "-fPIC"])
    compiler += [str(source), "-o", str(dynamic)]
    if sys.platform != "darwin":
        compiler.append("-ldl")
    subprocess.run(compiler, check=True, timeout=30)
    hook = "DYLD_INSERT_LIBRARIES" if sys.platform == "darwin" else "LD_PRELOAD"
    return {hook: str(dynamic)}


def pause_rename(tmp, name, *, source):
    arm, entered, release = [tmp / f for f in ("arm", "entered", "release")]
    environment = dict(os.environ, **interpose(tmp, source))
    parked = dict(environment, ORI_TEST_RENAME_ARM=str(arm), ORI_TEST_RENAME_ENTERED=str(entered),
                  ORI_TEST_RENAME_RELEASE=str(release), ORI_TEST_RENAME_NAME=name)
    return arm, entered, release, parked


def opened(pid, directory, descriptor):
    expected = os.fstat(descriptor)
    files = Path(f"/proc/{pid}/fd")
    if files.exists():
        for fd in files.iterdir():
            try:
                if os.path.samestat(fd.stat(), expected):
                    return True
            except FileNotFoundError:
                continue
        return False
    names = subprocess.check_output(["lsof", "-nP", "-p", str(pid), "-Fn"], text=True, timeout=5)
    return "n" + str(directory) in names.splitlines() and os.path.samestat(directory.stat(), expected)


def launch(stack, command, project, *, env=None):
    process = subprocess.Popen(command, cwd=project, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    def reap():
        if process.poll() is None:
            process.kill()
        if not process.stdout.closed:
            process.communicate(timeout=5)
    stack.callback(reap)
    return process
