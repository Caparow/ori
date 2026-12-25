import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFile, stat } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { browserCoverage } from "./browser-coverage.mjs";

export async function stopProcess(proc, signal) {
  if (!proc || proc.exitCode != null || proc.signalCode) return;
  const done = new Promise((r) => proc.once("exit", r));
  proc.kill(signal);
  await done;
}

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

export function browserSession(directory) {
  let chrome, ws;
  const errors = [];
  const pending = new Map();
  let seq = 0;
  // Expected JavaScript prompts, answered in order; a prompt without one is an error.
  const expected = [];
  let prompts = 0;
  let mainFrameNavigations = 0;
  let captureCoverage;
  const wait = (check, description) => waitWithin(WAIT_DEADLINE_MS, check, description);
  async function waitWithin(deadlineMs, check, description) {
    const deadline = Date.now() + deadlineMs;
    let value;
    do {
      value = await check();
      if (value) return value;
      await pause(POLL_INTERVAL_MS);
    } while (Date.now() < deadline);
    const body = ws?.readyState === 1
      ? await evaluate("document.body?.innerText?.slice(-1400)")
      : null;
    throw Error(description + "; last page: " + body + "; exceptions: " + errors.join(", "));
  }
  function cdp(method, params = {}) {
    const id = ++seq;
    return new Promise((done, fail) => {
      const timer = setTimeout(() => {
        pending.delete(id);
        fail(Error("No reply to CDP " + method + " within " + CDP_DEADLINE_MS + " ms: " +
          (params.expression ?? JSON.stringify(params)).slice(0, 300)));
      }, CDP_DEADLINE_MS);
      pending.set(id, { done: (v) => { clearTimeout(timer); done(v); }, fail: (e) => { clearTimeout(timer); fail(e); } });
      ws.send(JSON.stringify({ id, method, params }));
    });
  }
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
    const targets = await (await fetch("http://127.0.0.1:" + port + "/json/list")).json();
    ws = new WebSocket(targets.find((t) => t.type === "page").webSocketDebuggerUrl);
    await new Promise((done, fail) => {
      ws.onopen = done;
      ws.onerror = fail;
    });
    const scripts = new Map();
    ws.onmessage = ({ data }) => {
      const v = JSON.parse(data);
      if (v.method === "Page.frameNavigated" && !v.params.frame.parentId) mainFrameNavigations++;
      if (v.id) {
        const p = pending.get(v.id);
        pending.delete(v.id);
        if (p === undefined) throw new Error("Reply to an unknown request id " + v.id + ": " + data);
        if (v.error) p.fail(Error(v.error.message));
        else p.done(v.result);
      }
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
    };
    await cdp("Runtime.enable");
    await cdp("Page.enable");
    captureCoverage = await browserCoverage(cdp, scripts);
    await cdp("Emulation.setDeviceMetricsOverride", {
      width: 1440,
      height: 900,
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
    assert.equal(expected.length, 0, "Expected prompts that never appeared");
    try {
      if (ws?.readyState === 1 && captureCoverage) await captureCoverage();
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
