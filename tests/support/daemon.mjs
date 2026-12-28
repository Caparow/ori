// Starts `ori serve` on its own state directory and waits until it reports the address it listens on.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";

// The ports of the owner's running daemons; tests/support/portal_fixture.py lists the same ports.
const RESERVED_PORTS = Object.freeze([7319, 7411, 7420]);
const STOP_MS = 5000;
const LOG_LIMIT = 8192;
const LISTENING = /Ori listening on (http:\/\/127\.0\.0\.1:\d+\/)/;

export async function stopProcess(proc, signal) {
  if (!proc || proc.exitCode != null || proc.signalCode || proc.pid === undefined) return;
  const done = new Promise((resolve) => proc.once("exit", resolve));
  const kill = setTimeout(() => proc.kill("SIGKILL"), STOP_MS);
  try {
    proc.kill(signal);
    await done;
  } finally {
    clearTimeout(kill);
  }
}

/**
 * Spawns `binary --port PORT serve ...extraArguments` with ORI_HOME=home. `wait(check, description)` polls check until it
 * returns a truthy value. Resolves to the process, its base URL (with the trailing slash), its port and the stderr read so far. A reserved port is refused before the process starts.
 */
export async function startDaemon({ binary, home, port, extraArguments, wait, name }) {
  assert(!RESERVED_PORTS.includes(Number(port)), "Refusing to start a daemon on the reserved port " + port);
  const daemon = spawn(binary, ["--port", port, "serve", ...extraArguments], {
    env: { ...process.env, ORI_HOME: home }, stdio: ["ignore", "ignore", "pipe"],
  });
  let log = "";
  let base;
  let failure;
  daemon.once("error", (error) => { failure = error; });
  daemon.stderr.setEncoding("utf8");
  daemon.stderr.on("data", (chunk) => {
    log = (log + chunk).slice(-LOG_LIMIT);
    base ??= log.match(LISTENING)?.[1];
  });
  try {
    base = await wait(() => {
      if (failure) throw failure;
      assert(!daemon.signalCode && daemon.exitCode === null, "Ori daemon exited: " + log);
      return base;
    }, name + " daemon listens");
  } catch (error) {
    await stopProcess(daemon, "SIGINT");
    throw error;
  }
  return { daemon, base, port: new URL(base).port, log: () => log };
}
