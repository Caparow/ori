import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { browserCoverage } from "./browser-coverage.mjs";
import { stopProcess } from "./daemon.mjs";
import { DESKTOP_VIEWPORT_HEIGHT, DESKTOP_VIEWPORT_WIDTH } from "./design.mjs";

// A suite's uncaught failure goes to stdout as well, so a log captured with `| tee` is never empty. The suites' finally
// blocks have run by then; the browser a failed session left behind is killed by its exit hook, the fixture by the
// closed stdin pipe.
process.on("uncaughtException", (error) => {
  console.log("UNCAUGHT " + (error?.stack ?? error));
  process.exit(1);
});

const CDP_DEADLINE_MS = 60000;
const WAIT_DEADLINE_MS = 15000;
const POLL_INTERVAL_MS = 50;

export function httpFetch(input, init) {
  const timeout = AbortSignal.timeout(CDP_DEADLINE_MS);
  const signal = init?.signal ? AbortSignal.any([init.signal, timeout]) : timeout;
  return fetch(input, { ...init, signal });
}

export async function within(operation, ms, description) {
  const end = performance.now() + ms;
  const timeout = () => Error(description + " exceeded " + ms + " ms");
  let timer;
  const deadline = new Promise((_, reject) => { timer = setTimeout(() => reject(timeout()), ms); });
  try {
    const value = await Promise.race([operation, deadline]);
    if (performance.now() >= end) throw timeout();
    return value;
  } finally {
    clearTimeout(timer);
  }
}

export async function connectCdp(url, notify) {
  const socket = new WebSocket(url);
  const opening = Promise.withResolvers();
  const pending = new Map();
  const disconnected = new AbortController();
  let seq = 0;
  function disconnect() {
    const error = Error("CDP WebSocket disconnected");
    opening.reject(error);
    disconnected.abort(error);
    for (const reply of pending.values()) reply.reject(error);
    pending.clear();
  }
  socket.onopen = opening.resolve;
  socket.onclose = socket.onerror = disconnect;
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (!message.id) return notify(message);
    const reply = pending.get(message.id);
    if (!reply && message.id <= seq) return; // Reply after a deadline.
    assert(reply, "Reply to an unknown request id " + message.id);
    if (message.error) reply.reject(Error(message.error.message));
    else reply.resolve(message.result);
  };
  try {
    await within(opening.promise, CDP_DEADLINE_MS, "Opening CDP WebSocket");
  } catch (error) {
    socket.close();
    throw error;
  }
  return {
    get open() { return socket.readyState === 1; },
    async send(method, params, sessionId) {
      disconnected.signal.throwIfAborted();
      const id = ++seq;
      const reply = Promise.withResolvers();
      pending.set(id, reply);
      try {
        socket.send(JSON.stringify({ id, method, params, sessionId }));
        return await within(reply.promise, CDP_DEADLINE_MS, "CDP " + method + " " + (params.expression ?? JSON.stringify(params)).slice(0, 300));
      } finally {
        pending.delete(id);
      }
    },
    async wait(operation, description) {
      const { signal } = disconnected;
      signal.throwIfAborted();
      const lost = Promise.withResolvers();
      const reject = () => lost.reject(signal.reason);
      signal.addEventListener("abort", reject);
      try {
        return await within(Promise.race([operation, lost.promise]), CDP_DEADLINE_MS, description);
      } finally {
        signal.removeEventListener("abort", reject);
      }
    },
    close() { socket.close(); },
  };
}

export function browserSession(directory) {
  let chrome, ws;
  const errors = [];
  // Expected JavaScript prompts, answered in order; a prompt without one is an error.
  const expected = [];
  let prompts = 0;
  let mainFrameNavigations = 0;
  let captureCoverage;
  const wait = (check, description) => waitWithin(WAIT_DEADLINE_MS, check, description);
  async function waitWithin(deadlineMs, check, description) {
    const deadline = performance.now() + deadlineMs;
    async function poll() {
      do {
        const value = await check();
        if (value) return value;
        await pause(POLL_INTERVAL_MS);
      } while (performance.now() < deadline);
      throw Error(description);
    }
    try {
      return await within(poll(), deadlineMs, description);
    } catch (error) {
      if (performance.now() < deadline) throw error;
      throw Error(description + " exceeded " + deadlineMs + " ms; exceptions: " + errors.join(", "), { cause: error });
    }
  }
  const cdp = (method, params = {}) => ws.send(method, params);
  async function evaluate(expression) {
    const v = await cdp("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    if (v.exceptionDetails) {
      throw Error(v.exceptionDetails.exception?.description || v.exceptionDetails.text);
    }
    return v.result.value;
  }
  async function startBrowser() {
    const candidates = [
      process.env.CHROME_BIN,
      "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
      "/usr/bin/google-chrome",
      "/usr/bin/chromium",
    ].filter(Boolean);
    let browser;
    for (const path of candidates) {
      if (await stat(path).catch(() => null)) {
        browser = path;
        break;
      }
    }
    assert(browser, "Set CHROME_BIN to a Chrome or Chromium executable");
    const profile = join(directory, "chrome");
    chrome = spawn(browser, [
      "--headless",
      "--disable-gpu",
      "--no-first-run",
      "--disable-background-networking",
      "--use-mock-keychain",
      "--password-store=basic",
      "--remote-debugging-port=0",
      "--user-data-dir=" + profile,
      "about:blank",
    ], { stdio: "ignore" });
    process.once("exit", () => chrome.kill("SIGKILL"));
    const port = await wait(async () => {
      if (chrome.exitCode != null) throw Error("Chrome exited " + chrome.exitCode);
      return (await readFile(join(profile, "DevToolsActivePort"), "utf8").catch(() => "")).split(
        "\n",
      )[0];
    }, "Chrome did not start");
    const targets = await (await httpFetch("http://127.0.0.1:" + port + "/json/list")).json();
    const scripts = new Map();
    ws = await connectCdp(targets.find((t) => t.type === "page").webSocketDebuggerUrl, (v) => {
      if (v.method === "Page.frameNavigated" && !v.params.frame.parentId) mainFrameNavigations++;
      if (v.method === "Debugger.scriptParsed" && v.params.url.startsWith("http://127.0.0.1:")) {
        const { scriptId, url, hash } = v.params;
        scripts.set(scriptId, { url, hash });
      }
      if (v.method === "Runtime.exceptionThrown") {
        errors.push(
          v.params.exceptionDetails.exception?.description || v.params.exceptionDetails.text,
        );
      }
      if (v.method === "Page.javascriptDialogOpening") {
        prompts += 1;
        const expectation = expected.shift();
        if (expectation === undefined) errors.push("Unexpected dialog: " + v.params.message);
        else expectation.answered = true;
        cdp("Page.handleJavaScriptDialog", { accept: expectation === undefined ? false : expectation.accept })
          .catch((e) => errors.push(e.message));
      }
    });
    await cdp("Runtime.enable");
    await cdp("Page.enable");
    captureCoverage = await browserCoverage(cdp, scripts);
    await cdp("Emulation.setDeviceMetricsOverride", {
      width: DESKTOP_VIEWPORT_WIDTH,
      height: DESKTOP_VIEWPORT_HEIGHT,
      deviceScaleFactor: 1,
      mobile: false,
    });
    if (process.env.ORI_TEST_CPU_THROTTLE) {
      await cdp("Emulation.setCPUThrottlingRate", { rate: Number(process.env.ORI_TEST_CPU_THROTTLE) });
    }
    // Moves the page's clock forward, for example across a local midnight after the fixture was seeded.
    if (process.env.ORI_TEST_PAGE_CLOCK_SHIFT_MS) {
      const shift = Number(process.env.ORI_TEST_PAGE_CLOCK_SHIFT_MS);
      assert(Number.isFinite(shift), "ORI_TEST_PAGE_CLOCK_SHIFT_MS is a number of milliseconds");
      await cdp("Page.addScriptToEvaluateOnNewDocument", { source: `(() => {
        const Real = Date;
        globalThis.Date = class extends Real {
          constructor(...args) { super(...(args.length ? args : [Real.now() + ${shift}])); }
          static now() { return Real.now() + ${shift}; }
        };
      })()` });
    }
  }
  /** Queue one expected prompt, answered with accept; returns the expectation, whose `answered` turns true. */
  function expectDialog({ accept }) {
    assert.equal(typeof accept, "boolean");
    const expectation = { accept, answered: false };
    expected.push(expectation);
    return expectation;
  }
  async function close() {
    try {
      assert.equal(expected.length, 0, "Expected prompts that never appeared");
      if (ws?.open && captureCoverage) await captureCoverage();
    } finally {
      ws?.close();
      await stopProcess(chrome, "SIGTERM");
    }
  }
  return { wait, waitWithin, cdp, evaluate, startBrowser, close, errors, expectDialog,
    mainFrameNavigations() { return mainFrameNavigations; },
    prompts() { return prompts; },
    captureCoverage() { return captureCoverage(); } };
}
