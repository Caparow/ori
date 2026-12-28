import { binding } from "./baboon.mjs";
import { createApi } from "../../src/admin/api.js";
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, readFile, rename } from "node:fs/promises";
import { join } from "node:path";
import { createInterface } from "node:readline";
import { fileURLToPath } from "node:url";
import { browserCoverage } from "./browser-coverage.mjs";
import { DESKTOP_VIEWPORT_HEIGHT, DESKTOP_VIEWPORT_WIDTH, PHONE_DEVICE_WIDTH, TABLET_VIEWPORT_WIDTH } from "./design.mjs";
import { stopProcess } from "./daemon.mjs";
import { browserSession, connectCdp, httpFetch, within } from "./browser.mjs";
import { mouseClick } from "./input.mjs";

/** Smallest height of a control at phone widths (book W13). */
export const TOUCH_HEIGHT = 40;
/** The height of a viewport set to a width of its own, as atViewport does. */
const VIEWPORT_HEIGHT = 900;
const LOCALE = "en-GB";
export const LAYOUTS = Object.freeze([[DESKTOP_VIEWPORT_WIDTH, DESKTOP_VIEWPORT_HEIGHT], [TABLET_VIEWPORT_WIDTH, 1180]]);
export const PHONE = Object.freeze([PHONE_DEVICE_WIDTH, 844]);
export const SCHEMES = Object.freeze(["light", "dark"]);
const TIMELINE_LIMIT = 100;
const POST_DATA_LIMIT = 1048576;
// browser.mjs starts Chrome with this profile below the session directory.
const PROFILE = "chrome";
const DOCUMENT_MARK = "oriPortalPreviousDocument";
const NUMERIC_TIME = String.raw`\b\d{4}-\d\d-\d\dT\d\d:\d\d`;
const REVISION = String.raw`\b(revision|r)\s?\d+\b`;
const CLOCK = String.raw`\b\d{1,2}:\d{2}\b`;
const MONTH = String.raw`(Jan(uary)?|Feb(ruary)?|Mar(ch)?|Apr(il)?|May|June?|July?|Aug(ust)?|Sep(t(ember)?)?|Oct(ober)?|Nov(ember)?|Dec(ember)?)`;
const NUMERIC_DATE = String.raw`\b\d{1,2}/\d{1,2}/\d{2,4}\b`;
const DATES = Object.freeze([
  String.raw`\b\d{1,2} ${MONTH}\b`,
  String.raw`\b${MONTH} \d{1,2}\b`,
  String.raw`\bago\b`,
  NUMERIC_DATE,
]);
const SHA_PREFIX = 8;
const BROWSER_TIMEOUT_MS = 15000;
const FIXTURE_START_MS = 120000;
const FIXTURE_STOP_MS = 15000;
const INVALID_INTERCEPTION = "Invalid InterceptionId.";
const OPENER_ERROR = "The new tab has an opener; open portal tabs with rel=noopener";
const PREVIEW_HOMES = Object.freeze({
  task: "document.querySelector('dialog[open] [data-dialog=task]')",
  decision: "document.querySelector('dialog[open] [data-dialog=decision],dialog[open] [data-dialog=task][data-tab=decisions]')",
  event: "['view','tab','dtab'].some((k)=>new URL(location.href).searchParams.get(k)==='timeline')",
  file: "['tab','dtab'].some((k)=>new URL(location.href).searchParams.get(k)==='files')",
});

// Page-side helpers shared by the data rules; evaluated as a prefix of each check.
const PAGE = `
const visible=(e)=>e.checkVisibility({visibilityProperty:true});
const digest=document.querySelector('dialog[open] [data-dialog=artifact] .file-digest .file-sha256');
const texts=(root,skip)=>{const out=[];const walk=document.createTreeWalker(root,NodeFilter.SHOW_TEXT);
  for(let n=walk.nextNode();n;n=walk.nextNode()){const e=n.parentElement;
    if(n.data.trim()&&e&&visible(e)&&!e.closest(skip))out.push({text:n.data.trim(),where:e.outerHTML.slice(0,160),digest:e===digest});}
  return out;};
const layers=()=>{const dialogs=[...document.querySelectorAll('dialog[open]')];
  return [{name:'page',root:document.body,inLayer:(e)=>!e.closest('dialog[open]')},
    ...dialogs.map((d)=>({name:'dialog#'+d.id,root:d,inLayer:()=>true}))];};
`;

/**
 * Closes the suite's session, then runs each teardown step in order; a step runs even when an earlier one threw. With a
 * failure, teardown errors are logged and the failure stays the one reported; otherwise report all teardown failures together.
 */
export async function finishSuite(session, failure, steps) {
  const problems = [];
  for (const step of [() => session.close(failure), ...steps]) {
    try {
      await step();
    } catch (error) {
      problems.push(error);
    }
  }
  if (failure === undefined && problems.length === 1) throw problems[0];
  if (failure === undefined && problems.length > 1) throw new AggregateError(problems, "Portal teardown failed");
  for (const problem of problems) console.error(problem);
}

export async function startWaitingFlow(api, scope, wait) {
  await api("flow_start", scope);
  await api("flow_await", { ...scope, ...wait });
}

export async function registerProject(api, project, key) {
  await mkdir(project);
  await api("project_add", { project, key });
}

export async function withParkedProjects(projects, action) {
  const parked = [];
  try {
    for (const project of projects) {
      await rename(project, project + "-parked");
      parked.push(project);
    }
    await action();
  } finally {
    for (const project of parked) await rename(project + "-parked", project);
  }
}

/** Start tests/support/portal_fixture.py and read its JSON line; stop() closes its stdin and waits for it. */
export async function startFixture(binary, directory, options, preload) {
  // Set the preload variable in Python so it reaches Ori on Darwin as well as Linux.
  const bootstrap = "import json, os, runpy, sys; os.environ.update(json.loads(sys.argv.pop(1))); " +
    "sys.argv.pop(0); runpy.run_path(sys.argv[0], run_name='__main__')";
  const seed = spawn("python3", [
    ...preload ? ["-c", bootstrap, JSON.stringify(preload)] : [],
    fileURLToPath(new URL("./portal_fixture.py", import.meta.url)),
    binary,
    directory,
    ...options,
  ], { stdio: ["pipe", "pipe", "inherit"] });
  const exited = once(seed, "exit");
  const lines = createInterface({ input: seed.stdout });
  async function stop() {
    lines.close();
    seed.stdin.end();
    try {
      const [code] = await within(exited, FIXTURE_STOP_MS, "Portal fixture shutdown");
      assert.equal(code, 0, "Portal fixture exit status");
    } finally {
      await stopProcess(seed, "SIGTERM");
    }
  }
  try {
    const line = lines[Symbol.asyncIterator]().next();
    const first = await within(Promise.race([line, exited.then(() => ({ done: true }))]), FIXTURE_START_MS, "Portal fixture announcement");
    assert(!first.done, "The portal fixture exited before printing its JSON line");
    return { fixture: JSON.parse(first.value), stop };
  } catch (error) {
    await stop().catch(problem => console.error(problem));
    throw error;
  }
}

function camel(key) {
  return key.replace(/_(.)/g, (_, c) => c.toUpperCase());
}

export function calls(requests, operation) {
  return requests.filter(({ url }) => new URL(url).pathname === methodPath(operation))
    .map(({ postData }) => readRequest(postData));
}

export function pageProgress() {
  const deadline = performance.now() + BROWSER_TIMEOUT_MS;
  const seen = new Set();
  return keys => {
    assert(performance.now() < deadline, "Fixture pagination exceeded the browser timeout");
    const size = seen.size;
    for (const key of keys) seen.add(JSON.stringify(key));
    assert(seen.size > size, "Pagination repeated a cursor or failed to add another record");
  };
}

export function methodPath(operation) {
  const method = camel(operation);
  return "/api/" + binding(method).service + "/" + method;
}

// Inspect only the supplied arguments. The generated codec emits null for absent fields.
export function readRequest(body) {
  const args = {};
  for (const [key, value] of Object.entries(JSON.parse(body))) {
    if (value === null) continue;
    const name = key.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
    if (["ifRevision", "limit", "offset", "length", "revision"].includes(key)) {
      args[name] = Number(value);
      assert(Number.isSafeInteger(args[name]));
    } else if (key === "author") {
      args.author = Object.fromEntries(Object.entries(value).filter(([, v]) => v !== null));
    } else if (typeof value === "object" && Object.hasOwn(value, "value")) {
      args[name] = value.value;
    } else if (key === "answer" && typeof value === "object") {
      args.answer = value.Choice ? Number(value.Choice.option) : value.Literal.text;
    } else args[name] = value;
  }
  return args;
}

/** Seed and inspect records with the same generated client as the portal. */
export function adminApi(port) {
  const origin = new URL("http://127.0.0.1:" + port);
  const { call } = createApi((path, init) => httpFetch(new URL(path, origin), init));
  // Replaying a page through interception requires the original wire payload.
  call.wire = async (name, args) => {
    const response = await httpFetch(new URL(methodPath(name), origin), {
      method: "POST",
      headers: { Origin: origin.origin, "Content-Type": "application/json" },
      body: JSON.stringify(Object.fromEntries(Object.entries(args).map(([key, value]) => [camel(key), value]))),
    });
    assert(response.ok, name + " " + response.status);
    return response.json();
  };
  return call;
}

/** Assert that every event recorded in project at or after since is owner-authored, and that there is one. */
export async function ownerWrites(api, project, since) {
  const items = [];
  for (const selection of [{}, { event: ["log"] }]) {
    const progress = pageProgress();
    let cursor = null;
    do {
      const page = await api("timeline", {
        project,
        since,
        limit: TIMELINE_LIMIT,
        ...selection,
        ...cursor ? { cursor } : {},
      });
      items.push(...page.items);
      cursor = page.next_cursor;
      if (cursor) progress([cursor]);
    } while (cursor);
  }
  assert(items.length, "No events in " + project + " since " + since);
  for (const item of items) {
    assert.equal(item.author?.kind, "owner", JSON.stringify(item));
  }
  return items;
}

/** Minimal CDP client on the browser endpoint: flattened sessions and event listeners. */
async function browserEndpoint(directory) {
  const [port, path] = (await readFile(join(directory, PROFILE, "DevToolsActivePort"), "utf8")).split("\n");
  const listeners = new Map();
  const connection = await connectCdp("ws://127.0.0.1:" + port + path, (v) => {
    for (const handler of listeners.get(v.method) ?? []) handler(v.params, v.sessionId);
  });
  return {
    ...connection,
    on(method, handler) {
      listeners.set(method, [...listeners.get(method) ?? [], handler]);
    },
  };
}

function consoleError(params) {
  if (!["error", "assert"].includes(params.type)) return null;
  return "console." + params.type + ": " + params.args.map((a) => a.value ?? a.description).join(" ");
}

/** Evaluated in the browser for tree IDs and status chips. */
export function clippedByAncestor(node) {
  const rect = node.getBoundingClientRect();
  for (let parent = node.parentElement; parent; parent = parent.parentElement) {
    const style = getComputedStyle(parent);
    if (style.display === "contents") continue;
    const box = parent.getBoundingClientRect();
    if (style.overflowX !== "visible" && (rect.left < box.left - 0.5 || rect.right > box.right + 0.5)) return true;
    if (style.overflowY !== "visible" && (rect.top < box.top - 0.5 || rect.bottom > box.bottom + 0.5)) return true;
  }
  return false;
}

export function portalSession(directory) {
  const browser = browserSession(directory);
  const { cdp, evaluate, wait, waitWithin, errors } = browser;
  const js = JSON.stringify;
  let endpoint, main;
  const sessions = new Map();
  const openers = [];
  let requests = null;
  let observeChange = null;
  const intercepts = [];
  const pendingResponses = new Map();
  const pendingPauses = new Set();
  const failedRequests = new Set();

  /** Prepare a new tab while it waits for the debugger, then let it run. */
  async function attachNewTab({ sessionId, targetInfo, waitingForDebugger }) {
    const tabCdp = (method, params = {}) => endpoint.send(method, params, sessionId);
    const tab = { errors: [], sessionId, targetId: targetInfo.targetId, scripts: new Map() };
    sessions.set(sessionId, tab);
    // A tab waiting for the debugger answers only after it resumes: queue the setup, resume, then await it.
    let resumed = false;
    const setup = [];
    const queue = (method, params = {}) => {
      if (resumed) return tabCdp(method, params);
      setup.push(tabCdp(method, params));
      return Promise.resolve({});
    };
    queue("Runtime.enable");
    // The locale override is per renderer process; a tab sharing the opener's process already has it.
    setup.push(tabCdp("Emulation.setLocaleOverride", { locale: LOCALE }).catch((e) =>
      assert.equal(e.message, "Another locale override is already in effect")
    ));
    tab.captureCoverage = await browserCoverage(queue, tab.scripts);
    if (waitingForDebugger) queue("Runtime.runIfWaitingForDebugger");
    resumed = true;
    await Promise.all(setup);
    const handle = tabHandle(tabCdp, tab);
    assert.equal(await handle.evaluate("new Intl.DateTimeFormat().resolvedOptions().locale"), LOCALE);
    return handle;
  }

  /**
   * Close a tab that shares its opener's renderer without letting its scripts run: they would enter the opener's
   * coverage counters. The tab answers only after it resumes, and the opener's action waits for that.
   */
  async function rejectOpenerTab({ sessionId, targetInfo }) {
    const tabCdp = (method, params = {}) => endpoint.send(method, params, sessionId);
    await Promise.all([
      tabCdp("Emulation.setScriptExecutionDisabled", { value: true }),
      tabCdp("Runtime.runIfWaitingForDebugger"),
    ]);
    await endpoint.send("Target.closeTarget", { targetId: targetInfo.targetId });
  }

  function tabHandle(tabCdp, tab) {
    async function tabEvaluate(expression) {
      const v = await tabCdp("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
      if (v.exceptionDetails) throw Error(v.exceptionDetails.exception?.description || v.exceptionDetails.text);
      return v.result.value;
    }
    return {
      errors: tab.errors,
      evaluate: tabEvaluate,
      url: () => tabEvaluate("location.href"),
      /** Capture the tab's coverage, close it and assert it logged no errors. */
      async close() {
        await tab.captureCoverage();
        await endpoint.send("Target.closeTarget", { targetId: tab.targetId });
        assert.deepEqual(tab.errors, []);
      },
      /** Close the tab without capturing coverage or asserting on its errors. */
      async discard() {
        sessions.delete(tab.sessionId);
        await endpoint.send("Target.closeTarget", { targetId: tab.targetId });
      },
    };
  }

  async function start() {
    await browser.startBrowser();
    await cdp("Emulation.setLocaleOverride", { locale: LOCALE });
    const { targetInfo } = await cdp("Target.getTargetInfo");
    endpoint = await browserEndpoint(directory);
    const attached = new Promise((done) => {
      endpoint.on("Target.attachedToTarget", (params) => {
        if (params.targetInfo.targetId === targetInfo.targetId) {
          main = params.sessionId;
          done();
          return;
        }
        const opener = openers.shift();
        if (!opener) errors.push("Unexpected new tab " + params.targetInfo.targetId);
        if (params.targetInfo.canAccessOpener) {
          rejectOpenerTab(params).then(
            () => opener?.fail(Error(OPENER_ERROR)),
            (e) => opener ? opener.fail(e) : errors.push(e.message),
          );
          return;
        }
        attachNewTab(params).then(
          (tab) => {
            if (!opener || opener.abandoned) return tab.discard();
            opener.done(tab);
          },
          (e) => opener && !opener.abandoned ? opener.fail(e) : errors.push(e.message),
        );
      });
    });
    endpoint.on("Runtime.consoleAPICalled", (params, sessionId) => {
      const message = consoleError(params);
      if (message) (sessionId === main ? errors : sessions.get(sessionId)?.errors)?.push(message);
    });
    endpoint.on("Runtime.exceptionThrown", (params, sessionId) => {
      // browser.mjs already records exceptions of the main page.
      sessions.get(sessionId)?.errors.push(
        params.exceptionDetails.exception?.description || params.exceptionDetails.text,
      );
    });
    endpoint.on("Debugger.scriptParsed", ({ scriptId, url, hash }, sessionId) => {
      if (url.startsWith("http://127.0.0.1:")) sessions.get(sessionId)?.scripts.set(scriptId, { url, hash });
    });
    function responseSettled({ requestId }, sessionId) {
      if (sessionId !== main) return;
      pendingResponses.get(requestId)?.resolve();
      pendingResponses.delete(requestId);
    }
    endpoint.on("Network.loadingFinished", responseSettled);
    endpoint.on("Network.loadingFailed", responseSettled);
    endpoint.on("Network.loadingFailed", ({ requestId }, sessionId) => {
      if (sessionId === main) failedRequests.add(requestId);
    });
    // Chrome reports neither loadingFinished nor loadingFailed for the requests a replaced document left unfinished.
    endpoint.on("Page.frameNavigated", ({ frame }, sessionId) => {
      if (sessionId !== main || frame.parentId) return;
      for (const [requestId, response] of pendingResponses) {
        if (response.loaderId !== frame.loaderId) responseSettled({ requestId }, sessionId);
      }
    });
    endpoint.on("Network.eventSourceMessageReceived", ({ eventName, data }, sessionId) => {
      if (sessionId === main && observeChange) observeChange(eventName, JSON.parse(data));
    });
    endpoint.on("Network.requestWillBeSent", (params, sessionId) => {
      if (sessionId !== main) return;
      const { url, method, postData, hasPostData } = params.request;
      // Chrome chooses response interception when the request starts, before a later pattern change.
      if (intercepts.some((i) => patternMatches(i.pattern, url)) && !pendingResponses.has(params.requestId)) {
        pendingResponses.set(params.requestId, { ...Promise.withResolvers(), loaderId: params.loaderId });
      }
      if (!requests) return;
      if (hasPostData && postData === undefined) errors.push("Post body above the capture limit: " + url);
      requests.push({ url, method, postData });
    });
    await endpoint.send("Target.setAutoAttach", {
      autoAttach: true,
      waitForDebuggerOnStart: true,
      flatten: true,
      filter: [{ type: "page" }],
    });
    await endpoint.wait(attached, "CDP target attachment");
    endpoint.on("Fetch.requestPaused", (params, sessionId) => {
      if (sessionId !== main) return;
      responseSettled({ requestId: params.networkId }, sessionId);
      const handling = paused(params).catch((e) => errors.push(e.message));
      pendingPauses.add(handling);
      handling.then(() => pendingPauses.delete(handling));
    });
    await endpoint.send("Runtime.enable", {}, main);
    await endpoint.send("Network.enable", { maxPostDataSize: POST_DATA_LIMIT }, main);
    await endpoint.send("Page.enable", {}, main);
  }

  /** CDP URL pattern: `*` matches any run of characters, `?` one character, `\\` escapes. */
  function patternMatches(pattern, url) {
    const source = pattern.replace(/\\(.)|([*?])|([.+^${}()|[\]\/\\])/g, (all, escaped, wild, special) =>
      escaped !== undefined ? "\\" + escaped : wild === "*" ? ".*" : wild === "?" ? "." : "\\" + special);
    return new RegExp("^" + source + "$").test(url);
  }

  async function syncIntercepts() {
    const active = intercepts.filter((i) => i.active);
    // An explicit empty list stops new matches while Fetch can still answer existing pauses.
    await endpoint.send("Fetch.enable", {
      patterns: active.map((i) => ({ urlPattern: i.pattern, requestStage: "Response" })),
    }, main);
  }

  async function paused({ requestId, networkId, request }) {
    const intercept = intercepts.find((i) => i.active && patternMatches(i.pattern, request.url));
    const choice = intercept === undefined
      ? "continue"
      : intercept.handler({ url: request.url, method: request.method, postData: request.postData ?? null }) ??
        "continue";
    if (choice === "hold") intercept.held.push({ requestId, networkId });
    else await answerRequest(requestId, choice);
  }

  // A navigation, a reload or the page itself can cancel a request while it is held; Chrome then drops its interception.
  // A request held past the portal's 30 s timeout and then answered is dropped the same way, without a report.
  async function answerRequest(requestId, choice) {
    try {
      await sendAnswer(requestId, choice);
    } catch (error) {
      if (error.message !== INVALID_INTERCEPTION) throw error;
    }
  }

  async function sendAnswer(requestId, choice) {
    if (choice === "continue") {
      await endpoint.send("Fetch.continueRequest", { requestId }, main);
    } else {
      const { status, headers, body } = choice.fulfill;
      await endpoint.send("Fetch.fulfillRequest", {
        requestId,
        responseCode: status,
        responseHeaders: Object.entries(headers).map(([name, value]) => ({ name, value })),
        body: Buffer.from(body).toString("base64"),
      }, main);
    }
  }

  /**
   * Pause the main page's requests matching pattern at the response stage and pass each to handler({url, method,
   * postData}), which returns "continue", "hold" or {fulfill: {status, headers, body}}; nothing means continue.
   * release() resumes held requests, or release({fulfill: {status, headers, body}}) answers them.
   * remove() releases remaining requests and stops intercepting.
   */
  async function interceptRequests(pattern, handler) {
    const intercept = { pattern, handler, held: [], active: true };
    intercepts.push(intercept);
    await syncIntercepts();
    async function release(choice = "continue") {
      const held = intercept.held.splice(0);
      for (const { requestId, networkId } of held) {
        await answerRequest(requestId, choice);
        failedRequests.delete(networkId);
      }
    }
    return {
      release,
      held: () => intercept.held.length,
      /** True once Chrome has reported failed every request this interception holds, and at least one is held. */
      failed: () => intercept.held.length > 0 && intercept.held.every(({ networkId }) => failedRequests.has(networkId)),
      async remove() {
        if (!intercept.active) return;
        intercept.active = false;
        await syncIntercepts();
        intercepts.splice(intercepts.indexOf(intercept), 1);
        await release();
        if (intercepts.length) return;
        try {
          await endpoint.wait(Promise.all(Array.from(pendingResponses.values(), (response) => response.promise)), "intercepted response drain");
          while (pendingPauses.size) await endpoint.wait(Promise.all(pendingPauses), "interception drain");
        } finally {
          await endpoint.send("Fetch.disable", {}, main);
        }
      },
    };
  }

  /** Queue one expected prompt; answered() waits until it appeared. */
  function expectDialog({ accept }) {
    const expectation = browser.expectDialog({ accept });
    return {
      answered: () => wait(() => expectation.answered, "Expected prompt (accept " + accept + ")"),
    };
  }

  const entry = () => evaluate("({id:history.state.id, href:location.href, length:history.length})");

  async function declineTraversal(delta) {
    const before = await entry();
    const prompts = browser.prompts();
    const decline = expectDialog({ accept: false });
    await evaluate(`(() => {
      window.restoredEntry = false;
      window.addEventListener("popstate", () => {
        window.addEventListener("popstate", () => { window.restoredEntry = true; }, { once: true });
      }, { once: true });
      history.go(${delta});
    })()`);
    await decline.answered();
    await wait(() => evaluate("window.restoredEntry"), "Corrective traversal");
    assert.deepEqual(await entry(), before);
    assert.equal(browser.prompts(), prompts + 1);
  }

  async function replaceDocument(command) {
    await browser.captureCoverage();
    const before = browser.mainFrameNavigations();
    // Back can restore a document marked by an earlier navigation.
    await evaluate("window." + DOCUMENT_MARK + "=" + before);
    await command();
    // Evaluating in the outgoing document can fail while Chrome destroys its execution context.
    await wait(() => browser.mainFrameNavigations() > before, "Main frame navigation committed");
    await wait(
      () => evaluate("window." + DOCUMENT_MARK + "!==" + before + " && document.readyState==='complete'"),
      "The document was replaced",
    );
  }

  async function navigate(url) {
    await replaceDocument(async () => {
      const { errorText } = await cdp("Page.navigate", { url });
      assert(!errorText, url + ": " + errorText);
    });
  }

  async function reload() {
    await replaceDocument(() => cdp("Page.reload"));
  }

  async function backToDocument() {
    await replaceDocument(() => evaluate("history.back()"));
  }

  /** Click with the mouse, as a user gesture, the one enabled element whose computed role and accessible name match. */
  async function clickByName(role, name) {
    const nodes = await wait(async () => {
      const { root } = await cdp("DOM.getDocument", { depth: 0 });
      const found = (await cdp("Accessibility.queryAXTree", { nodeId: root.nodeId, accessibleName: name, role }))
        .nodes.filter((n) => !n.ignored);
      return found.length ? found : null;
    }, role + " named " + name);
    assert.equal(nodes.length, 1, "Elements with role " + role + " named " + name);
    const { object } = await cdp("DOM.resolveNode", { backendNodeId: nodes[0].backendDOMNodeId });
    const { result } = await cdp("Runtime.callFunctionOn", {
      objectId: object.objectId,
      functionDeclaration: `function(){if(this.disabled)return null;this.scrollIntoView({block:'center',inline:'center'});
        const r=this.getBoundingClientRect(),x=r.left+r.width/2,y=r.top+r.height/2,hit=document.elementFromPoint(x,y);
        return hit&&this.contains(hit)?{x,y}:null}`,
      returnByValue: true,
    });
    assert(result.value, role + " named " + name + " is disabled or covered at its centre");
    await mouseClick(cdp, result.value);
  }

  async function checkToastPaint() {
    assert(await evaluate(`Boolean(document.querySelector('#toasts[role=status][aria-live=polite] .toast'))`),
      "The notification belongs to a polite status region");
    assert(await evaluate(`(() => {
      const toast = document.querySelector("#toasts .toast");
      const box = toast.getBoundingClientRect();
      return toast.contains(document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2));
    })()`), "The toast receives the hit at its centre");
  }

  async function releaseResponse(hold, method, ...paths) {
    await evaluate(`(()=>{
      const method=${js(method)},read=Response.prototype[method],pending=${js(paths)};
      window.responseConsumed=false;
      Response.prototype[method]=async function(){
        const data=await read.call(this);
        const index=pending.indexOf(new URL(this.url).pathname);
        if(index>=0)pending.splice(index,1);
        if(!pending.length){
          Response.prototype[method]=read;
          requestAnimationFrame(()=>{window.responseConsumed=true;});
        }
        return data;
      };
    })()`);
    await hold.release();
    await wait(() => evaluate("window.responseConsumed"), paths.join(", ") + " responses consumed");
    await evaluate("delete window.responseConsumed");
  }

  function rects(selector) {
    return evaluate(`[...document.querySelectorAll(${js(selector)})].map((e)=>{
      const r=e.getBoundingClientRect();return {left:r.left,top:r.top,right:r.right,bottom:r.bottom,width:r.width,height:r.height};})`);
  }

  function viewport(width, height) {
    return cdp("Emulation.setDeviceMetricsOverride", { width, height, deviceScaleFactor: 1, mobile: false });
  }

  /** Run body at a width of VIEWPORT_HEIGHT, then restore the viewport the page had. */
  async function atViewport(width, body) {
    const [originalWidth, originalHeight] = await evaluate("[innerWidth, innerHeight]");
    await viewport(width, VIEWPORT_HEIGHT);
    try {
      return await body();
    } finally {
      await viewport(originalWidth, originalHeight);
    }
  }

  async function layout(width, height, scheme) {
    await viewport(width, height);
    await cdp("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: scheme }] });
  }

  /** Run fn({width, height, scheme}) at each layout of the matrix, then restore 1440×900 light. */
  async function forEachLayout(fn, { phone }) {
    assert.equal(typeof phone, "boolean");
    for (const [width, height] of phone ? [...LAYOUTS, PHONE] : LAYOUTS) {
      for (const scheme of SCHEMES) {
        await layout(width, height, scheme);
        await fn({ width, height, scheme });
      }
    }
    await layout(...LAYOUTS[0], SCHEMES[0]);
  }

  /**
   * Run action and return the page tab it opens, attached before its scripts run. The whole call, including the
   * attach, is bounded by BROWSER_TIMEOUT_MS. Only tabs without an opener are accepted: a tab sharing its opener's
   * renderer resets the opener's coverage counters. Tabs are paired with calls by attach order, so calls must not
   * overlap.
   */
  async function newTab(action) {
    const opener = { abandoned: false };
    const opened = new Promise((done, fail) => Object.assign(opener, { done, fail }));
    let timer;
    const deadline = new Promise((_, fail) => {
      timer = setTimeout(() => fail(Error("No tab opened within " + BROWSER_TIMEOUT_MS + " ms")), BROWSER_TIMEOUT_MS);
    });
    const outcome = Promise.race([opened, deadline]);
    outcome.catch(() => {}); // Reported through the awaits below; this keeps a late rejection from being unhandled.
    openers.push(opener);
    let tab = null;
    try {
      await Promise.race([action(), deadline]);
      tab = await outcome;
      assert.equal(await Promise.race([tab.evaluate("window.opener === null"), deadline]), true, OPENER_ERROR);
      const accepted = tab;
      tab = null;
      return accepted;
    } finally {
      clearTimeout(timer);
      opener.abandoned = true;
      const index = openers.indexOf(opener);
      if (index >= 0) openers.splice(index, 1);
      await tab?.discard();
    }
  }

  async function waitForChange(project, write) {
    assert.equal(observeChange, null);
    let delivered = false;
    observeChange = (name, data) => {
      if (name === "change" && data.project === project ||
          name === "snapshot" && data.projects.some(row => row.project === project)) delivered = true;
    };
    try {
      await write();
      await wait(() => delivered, "Change event for " + project);
      await evaluate("new Promise(resolve => requestAnimationFrame(() => resolve(true)))");
    } finally {
      observeChange = null;
    }
  }

  /** Run action, which must await its outcome, and return the requests the page sent meanwhile. */
  async function captureRequests(action) {
    // The endpoint reports page requests apart from page replies: a round trip delivers those issued before this call.
    await endpoint.send("Runtime.evaluate", { expression: "0" }, main);
    assert.equal(requests, null, "Request captures do not nest");
    requests = [];
    try {
      await action();
      // Events of the endpoint session arrive apart from page replies; a round trip delivers the pending ones.
      await endpoint.send("Runtime.evaluate", { expression: "0" }, main);
      return requests;
    } finally {
      requests = null;
    }
  }

  /**
   * D1: no (project, task ID) pair repeats among the item lists of the main column or of an open dialog.
   * Rows without a data-project ancestor count as the screen's single project.
   */
  async function uniqueItems() {
    const repeated = await evaluate(`(()=>{
      const main=document.querySelector('main');
      if(!main)return ['no main element'];
      return [main,...document.querySelectorAll('dialog[open]')].flatMap((root)=>{
        const seen=new Set();
        const edges=[...root.querySelectorAll('[data-edge]')].map((e)=>e.dataset.edge);
        return [...root.querySelectorAll('[data-task-id]')]
          .filter((e)=>e.closest('[data-list]')?.dataset.list==='items'&&(root.tagName==='DIALOG'||!e.closest('dialog')))
          .map((e)=>(e.closest('[data-project]')?.dataset.project??'(screen project)')+' '+e.dataset.taskId)
          .concat(edges).filter((pair)=>seen.has(pair)||!seen.add(pair));
      });})()`);
    assert.deepEqual(repeated, [], "D1 repeated items");
  }

  /** Ledger IDs stay in details. Only artifact previews show the full stored file digest. */
  async function systemDataHidden(known) {
    const values = [...known.eventIds, ...known.sessions, ...known.sha256, ...known.sha256.map((v) => v.slice(0, SHA_PREFIX))];
    const leaks = await evaluate(`(()=>{${PAGE}
      const patterns=[new RegExp(${js(NUMERIC_TIME)}),new RegExp(${js(REVISION)},'i')];
      const values=${js(values)};
      return texts(document.body,'details').filter(({text,where,digest})=>{
        const revision=where.includes('data-revision=') && /^r[0-9]+$/.test(text);
        const round=where.includes('class="flow-stamp"') && /^R[0-9]+$/.test(text);
        const prefix=where.includes('data-prefix=') && /^sha256:[0-9a-f]{8}…$/.test(text);
        const allowed=digest&&/^[0-9a-f]{64}$/.test(text);
        return !(revision||round||prefix||allowed)&&(patterns.some((p)=>p.test(text))||values.some((v)=>text.includes(v)));
      });})()`);
    assert.deepEqual(leaks, [], "D2 visible system data");
  }

  /** D3: times are <time datetime title> elements; one visible zone label per layer that shows a time. */
  async function localTimes() {
    const probe = () => evaluate(`(()=>{${PAGE}
      const patterns=${js([CLOCK, ...DATES])}.map((p)=>new RegExp(p));
      const {timeZone,locale}=new Intl.DateTimeFormat().resolvedOptions();
      const bare=[...document.querySelectorAll('time')].filter(t=>{
        if(!t.dateTime||!t.title)return true;
        const day=/^\\d{4}-\\d{2}-\\d{2}$/.test(t.dateTime);
        const instant=new Date(t.dateTime+(day?'T00:00:00':''));
        const expected=day?instant.toLocaleDateString(locale,{dateStyle:'full'}):
          instant.toLocaleString(locale,{dateStyle:'full',timeStyle:'long',timeZone});
        return t.title!==expected;
      }).map(t=>t.outerHTML);
      const text=texts(document.body,'time,details').filter(({text})=>patterns.some((p)=>p.test(text)));
      const zones=layers().map(({name,root,inLayer})=>{
        const shown=(s)=>[...root.querySelectorAll(s)].filter((e)=>inLayer(e)&&visible(e)).length;
        const wrong=[...root.querySelectorAll('[data-zone]')].some(e=>inLayer(e)&&visible(e)&&
          (e.textContent!==timeZone||e.title!=='Times in '+timeZone));
        return {name,times:shown('time'),zones:shown('[data-zone]'),wrong};
      }).filter(({times,zones,wrong})=>wrong||zones!==(times?1:0));
      return {bare,text,zones};})()`);
    const settled = { bare: [], text: [], zones: [] };
    let found;
    try {
      // The shell moves zone labels after late rows arrive; wait for the state, not for a frame.
      await wait(async () => {
        found = await probe();
        return found.bare.length === 0 && found.text.length === 0 && found.zones.length === 0;
      }, "D3 local times");
    } catch (error) {
      assert.deepEqual(found, settled, "D3 local times");
      throw error;
    }
  }

  /** D4: every preview row is a focusable button or link; one sample per kind opens its home. Reloads the page. */
  async function previewsActivate(expected = []) {
    const previews = await evaluate(`[...document.querySelectorAll('[data-preview]')].map((e,index)=>({index,
      kind:e.dataset.preview,focusable:(e.tagName==='BUTTON'||(e.tagName==='A'&&e.hasAttribute('href')))&&!e.disabled&&e.tabIndex>=0}))`);
    assert.deepEqual(previews.filter((p) => !p.focusable), [], "D4 previews that are not focusable buttons or links");
    const origin = await evaluate("location.href");
    for (const kind of expected) assert(previews.some(p => p.kind === kind), "Missing " + kind + " preview");
    for (const kind of new Set(previews.map((p) => p.kind))) {
      assert(Object.hasOwn(PREVIEW_HOMES, kind), "D4 unknown preview kind " + kind);
      const selected = await wait(() => evaluate(`(()=>{
        const preview=[...document.querySelectorAll('[data-preview=${kind}]')].find((e)=>e.checkVisibility());
        if(!preview)return false;
        const picked={id:preview.dataset.taskId,project:preview.dataset.project,url:preview.href};
        preview.click();
        return picked;
      })()`), "D4 visible " + kind + " preview");
      await wait(() => evaluate("Boolean(" + PREVIEW_HOMES[kind] + ")"), "D4 " + kind + " preview opens its home");
      const current = new URL(await evaluate("location.href"));
      assert.notEqual(current.href, origin);
      if (kind === "task") {
        assert.deepEqual(["tproject", "task", "dtab"].map(k => current.searchParams.get(k)), [selected.project, selected.id, "flow"]);
        assert.equal(await evaluate("document.querySelector('dialog[open] [data-dialog=task]').dataset.task"), selected.id);
      } else if (kind === "decision") {
        assert.equal(await evaluate("document.activeElement.closest('.dcard')?.dataset.taskId"), selected.id);
      } else if (kind === "event") {
        assert.equal(current.href, selected.url);
        if (selected.id) assert.deepEqual(["tl_project", "tl_task"].map(k => current.searchParams.get(k)), [selected.project, selected.id]);
      }
      await navigate(origin);
    }
  }

  /** D5: at most one open dialog; an open modal host holds exactly one dialog or form root. */
  async function singleDialog() {
    const state = await evaluate(`({open:document.querySelectorAll('dialog[open]').length,
      roots:document.querySelector('dialog#modal[open]')?.querySelectorAll('[data-dialog],[data-form]').length??null})`);
    assert(state.open <= 1, "D5 open dialogs: " + state.open);
    assert(state.roots === null || state.roots === 1, "D5 modal roots: " + state.roots);
  }

  /** D5: a secondary dialog replaces the task dialog and its close restores the same task and tab. */
  async function secondaryDialogReturns(open, close) {
    const root = "document.querySelector('dialog#modal[open]')?.querySelector('[data-dialog],[data-form]')";
    const before = await evaluate(`(()=>{const e=${root};
      return e?.dataset.dialog==='task'?{task:e.dataset.task,tab:e.dataset.tab}:null})()`);
    assert(before, "D5 a task dialog is open");
    const project = () => evaluate("new URL(location.href).searchParams.get('tproject')");
    const path = await project();
    assert(path, "D5 the task dialog has a project");
    await open();
    await wait(() => evaluate(`(()=>{const e=${root};return Boolean(e)&&e.dataset.dialog!=='task'&&e.dataset.dialog!=='loading'})()`), "D5 secondary dialog");
    await singleDialog();
    await close();
    await wait(() =>
      evaluate(`(()=>{const e=${root};
        return e?.dataset.dialog==='task'&&e.dataset.task===${js(before.task)}&&e.dataset.tab===${js(before.tab)}})()`),
      "D5 the task dialog returns on " + before.task + " " + before.tab);
    assert.equal(await project(), path, "D5 the task dialog returns in the same project");
    await singleDialog();
  }

  /** Reject absent values in text and accessible labels. */
  async function noAbsentValues() {
    const found = await evaluate(`(()=>{const out=[];const absent=/\\b(?:null|undefined)\\b/;const walk=document.createTreeWalker(document.body,NodeFilter.SHOW_TEXT);
      for(let n=walk.nextNode();n;n=walk.nextNode()){const t=n.data.trim();
        if(absent.test(t))out.push(n.parentElement?.outerHTML.slice(0,160)??t);}
      for(const e of document.querySelectorAll('[title],[aria-label]')){
        for(const a of ['title','aria-label'])if(absent.test(e.getAttribute(a)??''))out.push(e.outerHTML.slice(0,160));}
      return out;})()`);
    assert.deepEqual(found, [], "Absent values in text or labels");
  }

  /** D1, D2, D3 and D5 on the current screen, and no text reading null or undefined. */
  async function checkScreen(known) {
    await noAbsentValues();
    await uniqueItems();
    await systemDataHidden(known);
    await localTimes();
    await singleDialog();
  }

  async function close(failure) {
    try {
      await browser.close();
    } catch (error) {
      if (failure === undefined) throw error;
      console.error(error);
    } finally {
      endpoint?.close();
    }
  }

  return {
    start, close, cdp, evaluate, wait, waitWithin, errors, navigate, reload, backToDocument, clickByName, rects, checkToastPaint, forEachLayout, layout, viewport, atViewport, newTab,
    captureRequests, waitForChange, uniqueItems, systemDataHidden, localTimes, previewsActivate, singleDialog,
    secondaryDialogReturns, checkScreen, expectDialog, interceptRequests, releaseResponse, entry, declineTraversal, prompts: browser.prompts,
  };
}
