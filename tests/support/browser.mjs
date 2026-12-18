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
  async function wait(check, description) {
    const deadline = Date.now() + 15000;
    let value;
    do {
      value = await check();
      if (value) return value;
      await pause(50);
    } while (Date.now() < deadline);
    const body = ws?.readyState === 1
      ? await evaluate("document.body?.innerText?.slice(-1400)")
      : null;
    throw Error(description + "; last page: " + body + "; exceptions: " + errors.join(", "));
  }
  function cdp(method, params = {}) {
    const id = ++seq;
    return new Promise((done, fail) => {
      pending.set(id, { done, fail });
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
      "--remote-debugging-port=0",
      "--user-data-dir=" + profile,
      "about:blank",
    ], { stdio: "ignore" });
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
  return { wait, cdp, evaluate, startBrowser, close, errors, expectDialog,
    mainFrameNavigations() { return mainFrameNavigations; },
    prompts() { return prompts; },
    captureCoverage() { return captureCoverage(); } };
}
