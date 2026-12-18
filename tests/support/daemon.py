"""Start a private Ori daemon and stop it when the callers ExitStack closes."""
import re
import signal
import subprocess


def start_daemon(stack, binary, home, environment, *options):
    daemon = subprocess.Popen(
        [binary, "--port", "0", "serve", *options], env=dict(environment, ORI_HOME=str(home)),
        stderr=subprocess.PIPE, text=True,
    )
    def stop():
        daemon.send_signal(signal.SIGINT)
        daemon.wait(timeout=10)
        daemon.stderr.close()
    stack.callback(stop)
    line = daemon.stderr.readline()
    port = re.search(r"127\.0\.0\.1:(\d+)/", line)
    assert port, line
    return [binary, "--port", port[1]]
