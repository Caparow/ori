"""Coordinate private daemon registration and filesystem publication checks."""
import os
import subprocess
import sys
import time


def call(base, project, *args):
    result = subprocess.run(base + list(args), cwd=project, capture_output=True,
                            text=True, timeout=15)
    assert result.returncode == 0, (args, result.stderr, result.stdout)
    return result.stdout


def wait_until(check, description):
    deadline = time.monotonic() + 15
    while not check():
        if time.monotonic() >= deadline:
            raise AssertionError(description)
        time.sleep(0.02)


def pause_rename(tmp, name, *, source):
    dynamic = tmp / ("pause.dylib" if sys.platform == "darwin" else "pause.so")
    compiler = ["cc", "-std=c11", "-O2"]
    if sys.platform == "darwin":
        compiler.append("-dynamiclib")
    else:
        compiler.extend(["-shared", "-fPIC"])
    compiler += [str(source), "-o", str(dynamic)]
    if sys.platform != "darwin":
        compiler.append("-ldl")
    subprocess.run(compiler, check=True)
    arm, entered, release = [tmp / f for f in ("arm", "entered", "release")]
    environment = dict(os.environ)
    hook = "DYLD_INSERT_LIBRARIES" if sys.platform == "darwin" else "LD_PRELOAD"
    parked = dict(environment, ORI_TEST_RENAME_ARM=str(arm), ORI_TEST_RENAME_ENTERED=str(entered),
                  ORI_TEST_RENAME_RELEASE=str(release), ORI_TEST_RENAME_NAME=name)
    parked[hook] = str(dynamic)
    return arm, entered, release, parked
