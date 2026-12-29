// Owner actions against a disposable ledger. Inspect the generated JSON as sent by the served page.
import assert from "node:assert/strict";
import { mkdtemp, realpath, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { startDaemon, stopProcess } from "./support/daemon.mjs";
import { CONTRAST_SOURCE, TOUCH_VIEWPORT_WIDTH } from "./support/design.mjs";
import { mousePress, pressKey } from "./support/input.mjs";
import { OWNER, pageProbes } from "./support/page.mjs";
import { adminApi, finishSuite, methodPath, portalSession, registerProject, TOUCH_HEIGHT } from "./support/portal.mjs";

const directory = await realpath(await mkdtemp(join(tmpdir(), "ori-portal-cleanup-")));
const session = portalSession(directory);
const { cdp, evaluate, wait, navigate, captureRequests, interceptRequests } = session;
const { attr, exists, shown, gone, visible, node, text, contains } = pageProbes(evaluate, wait);
const click = selector => mousePress(cdp, evaluate, wait, selector);
const press = (key, modifiers) => pressKey(cdp, key, modifiers);
const js = JSON.stringify;
const frame = () => evaluate("new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve(true))))");
const focus = selector => node(selector, "focus()");
const focused = selector => evaluate("document.activeElement.matches(" + js(selector) + ")");
const disabled = selector => node(selector, "disabled");
const value = selector => node(selector, "value");
const count = selector => evaluate("document.querySelectorAll(" + js(selector) + ").length");
const pick = scope => scope + " .bulk-check input";
const filters = ".tree-tools button[data-task-filters]";
const statusFilter = ".tree-subfilters select";
const action = name => "[data-bulk=" + name + "]";
const dialog = ".bulk-dialog";
const save = dialog + " .dlg-foot .you";
const approve = dialog + " .dlg-foot .danger";
const cancel = dialog + " .dlg-foot [autofocus]";
const review = dialog + " .bulk-extra button";
const rename = "input[name=newName]";
const fileRow = (task, name) => ".file-row[data-owner=" + js(task ?? "Project") + "][data-file=" + js(name) + "]";
const calls = (requests, operation) => requests.filter(r => r.url.endsWith(methodPath(operation))).map(r => JSON.parse(r.postData));
const waitEnabled = selector => wait(async () => await visible(selector) && !await disabled(selector), "Enabled " + selector);
const scoped = (project, id) => '[data-project=' + js(project) + '] [data-task-id=' + js(id) + ']';
const taskId = id => "[data-task-id=" + js(id) + "]";
const task = (api, project, id) => api("task_show", { project, task: id });
const add = async (api, project, title, fields) =>
  (await api("task_add", { project, title, author: OWNER, type: "task", ...fields })).id;
const store = (api, file, body, previous) => api("artifact_add", { ...file, author: OWNER, filename: file.name,
  bytes_base64: Buffer.from(body).toString("base64"), ...previous ? { if_revision: previous.revision } : {} });

async function input(selector, next) {
  await shown(selector);
  assert.equal(await evaluate(`(()=>{const i=document.querySelector(${js(selector)});i.focus();i.value=${js(next)};
    for(const type of ["input","change"])i.dispatchEvent(new Event(type,{bubbles:true}));return i.value})()`), next);
}

async function choose(selector) {
  await click(pick(selector));
  await wait(() => node(pick(selector), "checked"), "Checked " + selector);
  assert(!await exists("#modal[open] [data-dialog=artifact]"));
}

async function submit() {
  await waitEnabled(save);
  await click(save);
  await gone(dialog);
}

async function checkReview(method, mutate, check, draft) {
  await mutate();
  const writes = calls(await captureRequests(async () => {
    await click(save);
    await shown(dialog + " .refusal");
    await shown(".bulk-latest.changed");
    assert(await disabled(save));
    await check();
    await draft();
    await click(review);
    await waitEnabled(save);
    await draft();
    await submit();
  }), method);
  assert.equal(writes.length, 2);
  const [before, after] = writes;
  assert(before.requestKey && after.requestKey);
  assert.notEqual(before.requestKey, after.requestKey);
  assert.deepEqual(before.items[0], after.items[0]);
  assert.notEqual(before.items[1].ifRevision, after.items[1].ifRevision);
  return after;
}

async function taskSelection(base, api, project, other, root, child, second) {
  await navigate(base + "?view=tasks");
  await shown(scoped(project, child));
  await click(".bulk-select");
  assert(await disabled(action("visible")), "Select visible needs a project");
  await focus(pick(scoped(project, child)));
  await press(" ");
  await contains(".bulk-count", "1 selected");
  assert(await disabled(pick(scoped(other, root))));
  assert.match(await attr(pick(scoped(other, root)), "aria-description"), /Clear/);
  assert(!await exists("#modal[open],.flow-hint:popover-open"));
  await click(scoped(project, root) + " .disc");
  await contains(".bulk-hint", "1 hidden");
  assert(await disabled(action("delete")));
  await click(action("drop"));
  await choose(scoped(project, root));
  await click(action("visible"));
  assert(!await node(pick(scoped(project, child)), "checked"));
  await click(action("clear"));
  await choose(scoped(project, root));
  await click(scoped(project, root) + " .disc");
  for (const mode of ["table", "swimlanes", "kanban", "tree"]) {
    const requests = await captureRequests(() => click("[data-task-view=" + mode + "]"));
    assert.deepEqual(requests, [], "Switching to " + mode + " while selecting needs no request");
    await contains(".bulk-count", "1 selected");
    assert.equal(await count(".bulk-check input:checked"), 1);
    assert.equal(await count("[data-project=" + js(project) + "]" + taskId(root) + " input:checked," +
      scoped(project, root) + " input:checked"), 1);
    if (mode === "table") {
      await click('[data-sort="title"]');
      assert.equal(await count(".bulk-check input:checked"), 1);
    }
  }
  await click(scoped(project, root) + " .title");
  await shown(".task-dialog");
  await press("Escape");
  await gone("#modal[open]");
  await contains(".bulk-count", "1 selected");
  await click(filters);
  await input(statusFilter, "blocked");
  await contains(".bulk-hint", "1 hidden");
  assert(await disabled(action("edit")));
  await input(statusFilter, "");
  await waitEnabled(action("edit"));
  await click(filters);
  assert(!await visible(statusFilter));
  await input(".tree-tools input[type=text]", "child");
  await shown(scoped(project, root) + ".context");
  assert(!await exists(pick(scoped(project, root))));
  assert(await disabled(action("edit")));
  await click(action("drop"));
  await click(action("visible"));
  await contains(".bulk-count", "1 selected");
  await input(".tree-tools input[type=text]", "");
  await shown(scoped(project, second));
  await api("task_update", { project, task: child, title: "Revised child", author: OWNER });
  await contains(".bulk-hint", "1 stale");
  assert(await disabled(action("edit")) && await disabled(action("delete")));
  await press("Escape");
  await contains(".bulk-count", "0 selected");
  await press("Escape");
  await shown(".bulk-select");
  assert(await focused(".bulk-select"));
}

async function editTasks(base, api, project, root, second) {
  await navigate(base + "?" + new URLSearchParams({ project }));
  await shown(taskId(second));
  await click(".bulk-select");
  await choose(taskId(root));
  await choose(taskId(second));
  await click(action("edit"));
  assert(await disabled(save));
  assert.equal(await value("select[name=status]"), "");
  await input("select[name=assignee]", "set");
  await input("input[name=value]", "Pat");
  await input("input[name=addTags]", " #ready, Ready");
  await input("input[name=removeTags]", "ready");
  assert(await disabled(save));
  await input("input[name=removeTags]", "old");
  await input("select[name=status]", "closed");
  assert(await disabled(save));
  await click("input[name=disposition][value=rejected]");
  await input("input[name=reason]", "Rejected");
  await press("Enter");
  assert(await visible(dialog));
  await input("select[name=status]", "blocked");
  assert(!await visible(".bulk-radio"));
  assert.equal(await value("input[name=reason]"), "");
  await input("input[name=reason]", "Waiting on access");
  const result = await checkReview("task_update_bulk",
    () => api("task_update", { project, task: second, assignee: "Alex", title: "Changed second", author: OWNER }),
    async () => {
      assert.equal((await task(api, project, root)).assignee, null);
      assert.match(await text(".bulk-latest.changed"), /Changed second.*Alex/);
    },
    async () => {
      assert.equal(await value("input[name=value]"), "Pat");
      assert.equal(await value("input[name=reason]"), "Waiting on access");
    });
  assert.deepEqual(result.assignee, { value: "Pat" });
  assert.deepEqual(result.addTags, ["ready"]);
  assert.deepEqual(result.removeTags, ["old"]);
  assert.equal(result.disposition, null);
  assert.equal(result.status, "blocked");
  for (const id of [root, second]) {
    const row = await task(api, project, id);
    assert.deepEqual([row.status, row.assignee, row.tags], ["blocked", "Pat", ["ready"]]);
    const { events } = await api("task_history", { project, task: id });
    assert(js(events).includes("Waiting on access"));
  }
  await wait(() => exists(taskId(second) + " [data-status=blocked]"), "Status refreshed");
  await click(filters);
  await input(statusFilter, "blocked");
  await shown(taskId(second));
  await choose(taskId(second));
  await click(action("edit"));
  await input("select[name=assignee]", "clear");
  await input("select[name=status]", "paused");
  const [cleared] = calls(await captureRequests(submit), "task_update_bulk");
  assert.deepEqual(cleared.assignee, { value: null });
  await gone(".tree " + taskId(second));
  assert.equal((await task(api, project, second)).assignee, null);
}

async function retryEdit(base, api) {
  const project = join(directory, "retry");
  await registerProject(api, project, "AB");
  const id = await add(api, project, "Retry", { tags: ["release"] });
  const history = async () => (await api("task_history", { project, task: id })).events.map(e => [e.type, e.revision]);
  assert.deepEqual(await history(), [["created", 1]]);
  for (const tag of ["release", "changed"]) {
    await navigate(base + "?" + new URLSearchParams({ project }));
    await shown(".tree " + taskId(id));
    await click(".bulk-select");
    await choose(taskId(id));
    await click(action("edit"));
    await input("input[name=addTags]", "release");
    // Adding an existing tag records an update without changing the revision.
    const writes = calls(await captureRequests(async () => {
      const lost = await interceptRequests("*" + methodPath("task_update_bulk"), () =>
        ({ fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Unavailable" } }));
      try {
        await click(save);
        await contains(dialog, "Reply lost");
        await waitEnabled(review);
        assert(await disabled(save));
      } finally {
        await lost.remove();
      }
      await click(review);
      await waitEnabled(save);
      if (tag === "changed") await input("input[name=addTags]", tag);
      await submit();
    }), "task_update_bulk");
    assert.equal(writes.length, 2);
    const [first, retry] = writes;
    assert(first.requestKey && retry.requestKey);
    assert.deepEqual(first.addTags, ["release"]);
    if (tag === "release") {
      assert.deepEqual(await history(), [["updated", 1], ["created", 1]], "Identical retry duplicated an update");
      assert.deepEqual(retry, first);
    } else {
      assert.notEqual(retry.requestKey, first.requestKey);
      assert.deepEqual(retry, { ...first, addTags: [tag], requestKey: retry.requestKey });
      const saved = await task(api, project, id);
      assert(saved.tags.includes(tag) && saved.revision > 1);
      assert.deepEqual(await history(), [["updated", saved.revision], ["updated", 1], ["updated", 1], ["created", 1]]);
    }
  }
}

async function deletionPreview(selector) {
  await click(selector);
  await shown("dialog[role=alertdialog] " + dialog);
  await waitEnabled(approve);
  assert(await focused(cancel));
  await contains(dialog, "permanent");
  await contains(dialog, "External");
}

function approvedWrite(requests, operation) {
  const writes = calls(requests, operation);
  const applied = writes.filter(write => !write.dryRun);
  assert.equal(applied.length, 1);
  const preview = writes.filter(write => write.dryRun).at(-1);
  assert.equal(preview.requestKey, null);
  assert.equal(preview.snapshot, null);
  const [write] = applied;
  assert(write.snapshot && write.requestKey);
  assert.deepEqual(write, { ...preview, dryRun: false, snapshot: write.snapshot, requestKey: write.requestKey });
  return write;
}

async function deleteTasks(base, api, project, root, child, second) {
  await navigate(base + "?" + new URLSearchParams({ project }));
  await shown(taskId(child));
  await click(".bulk-select");
  await choose(taskId(root));
  await choose(taskId(second));
  const trigger = action("delete");
  const cancelled = await captureRequests(async () => {
    await deletionPreview(trigger);
    await contains(".bulk-preview", "(1 additional descendant)");
    await focus(approve);
    await press("Tab");
    assert(await focused(dialog + " .close-x"));
    await press("Tab", 8);
    assert(await focused(approve));
    await press("s", 2);
    await press("Enter", 4);
    assert(await visible(dialog));
    await press("Escape");
    await gone(dialog);
    assert(await focused(trigger));
    await deletionPreview(trigger);
    await click(cancel);
    await gone(dialog);
  });
  assert(calls(cancelled, "task_delete").every(call => call.dryRun));
  const requests = await captureRequests(async () => {
    await deletionPreview(trigger);
    await api("task_update", { project, task: child, title: "Changed descendant", author: OWNER });
    await click(approve);
    await shown(dialog + " .refusal");
    assert(await disabled(approve));
    await click(review);
    await waitEnabled(approve);
    const response = await interceptRequests("*" + methodPath("task_delete"), () => "hold");
    try {
      await click(approve);
      await wait(() => response.held() === 1, "Task deletion receipt pending");
      await shown(".project-empty");
      await response.release();
      await gone(dialog);
      await gone(taskId(root));
      assert(await focused("#view h1"), "An empty project restores heading focus");
      await contains("#toasts", "Deleted 3 tasks.");
    } finally {
      await response.remove();
    }
  });
  const writes = calls(requests, "task_delete");
  assert.equal(writes.length, 4);
  const first = approvedWrite(requests.filter(r => r.url.endsWith(methodPath("task_delete"))).slice(0, 2), "task_delete");
  const last = approvedWrite(requests.filter(r => r.url.endsWith(methodPath("task_delete"))).slice(2), "task_delete");
  assert.notEqual(last.snapshot, first.snapshot);
  assert.notEqual(last.requestKey, first.requestKey);
  assert(last.recursive);
  assert.deepEqual(last.items.map(row => row.task), [root, second]);
  for (const id of [root, child, second]) await assert.rejects(task(api, project, id), error => error.code === "not_found");
}

async function checkFileGutter(selector) {
  const geometry = await evaluate(`(() => {
    const row = document.querySelector(${js(selector)});
    const table = row.closest(".file-table");
    const rect = selector => row.querySelector(selector).getBoundingClientRect();
    const name = rect(".file-name");
    const hit = document.elementFromPoint(name.left + 1, name.top + name.height / 2);
    return {
      width: table.offsetWidth, checkbox: rect(".bulk-check").right, icon: rect(".file-icon").left,
      header: table.querySelector(".file-header span").getBoundingClientRect().left,
      owner: rect(".file-owner").left, name: name.left, hit: hit.className,
      overflow: row.scrollWidth - row.clientWidth
    };
  })()`);
  const { checkbox, icon, header, owner, name, hit, overflow } = geometry;
  assert(checkbox < Math.min(icon, name, owner) && header === icon, js(geometry));
  assert.equal(hit, "file-name", js(geometry));
  assert.equal(overflow, 0, js(geometry));
  return geometry.width;
}

async function prune(base, api, drawer) {
  const project = join(directory, drawer ? "drawer" : "project");
  await registerProject(api, project, drawer ? "DRAW" : "PAGE");
  const root = await add(api, project, "Reports", {});
  const file = { project, task: root, name: "report.txt" };
  const pinned = await store(api, file, "pinned");
  const old = await store(api, file, "old", pinned);
  const current = await store(api, file, "current", old);
  assert.deepEqual([pinned.revision, old.revision, current.revision], [3, 4, 5]);
  await api("task_log", { project, task: root, author: OWNER, text: "Prior report", artifact: file.name,
    artifact_owner: root, artifact_revision: 3 });
  const child = await add(api, project, "Evidence", { parent: root });
  const extra = { project, name: "extra.txt", ...drawer ? { task: child } : {} };
  await store(api, extra, "keep");
  await navigate(base + "?" + new URLSearchParams(drawer ? { project, tproject: project, task: root, dtab: "log" } :
    { project, tab: "files" }));
  const scope = drawer ? "#modal " : "#view ";
  const report = scope + fileRow(root, file.name);
  const once = scope + fileRow(extra.task, extra.name);
  const draft = ".task-log textarea";
  const pin = ".task-pin select";
  if (drawer) {
    await input(draft, "Unsent evidence");
    await click(".task-log button[aria-expanded=false]");
    await input(pin, await node(pin, "options[1].value"));
    assert.equal(await node(pin, "selectedOptions[0].text"), extra.name);
    await click("#task-tab-files");
  }
  await shown(report);
  assert.equal(await text(report + " .file-owner"), root);
  await click(report + " [data-revision]");
  await click(report + " summary");
  const links = report + " .file-revision a";
  await contains(report, "Download r4");
  await click(scope + ".bulk-select");
  await choose(once);
  await choose(report);
  for (const width of [640, 820]) await session.atViewport(width, async () => {
    await frame();
    await checkFileGutter(report);
  });
  for (const width of [500, 600, 670]) {
    await node(scope + ".file-table", "style.setProperty('width','" + width + "px')");
    assert.equal(await checkFileGutter(report), width);
  }
  await node(scope + ".file-table", "style.removeProperty('width')");
  const trigger = scope + action("delete");
  const keep = "input[name=keepCurrent][value=true]";
  const whole = "input[name=keepCurrent][value=false]";
  const delayed = await interceptRequests("*" + methodPath("artifact_delete"), ({ postData }) => {
    const fields = JSON.parse(postData);
    if (fields.dryRun && fields.keepCurrent) return "hold";
  });
  try {
    await click(trigger);
    await wait(() => delayed.held() === 1, "First preview is pending");
    assert(await node(keep, "checked"));
    await click(whole);
    await shown(dialog + " .refusal");
    await delayed.release();
    await frame();
    assert(await disabled(approve));
    assert(await visible(dialog + " .refusal"));
    await click(cancel);
  } finally {
    await delayed.remove();
  }
  const requests = await captureRequests(async () => {
    await deletionPreview(trigger);
    assert(await node(keep, "checked"));
    await contains(".bulk-preview", "1 revision");
    await click(approve);
    await gone(dialog);
    await contains(report, "2 revisions");
    await contains(report, "Download r3");
  });
  const applied = approvedWrite(requests, "artifact_delete");
  assert(applied.keepCurrent);
  assert.deepEqual(applied.items.map(({ name, task }) => [name, task]), [[extra.name, extra.task ?? null], [file.name, root]]);
  assert.equal(await text(report + " [data-revision]"), "r5");
  assert.deepEqual(await evaluate(`[...document.querySelectorAll(${js(links)})].map(a=>a.innerText)`), ["Download r5", "Download r3"]);
  assert.deepEqual((await api("artifact_show", { ...file, versions: true })).versions.map(row => row.revision), [5, 3]);
  await choose(report);
  await click(trigger);
  await contains(".bulk-preview", "Nothing eligible");
  assert(await disabled(approve));
  await click(cancel);
  await click(scope + action("clear"));
  if (drawer) {
    await click("#task-tab-log");
    assert.equal(await value(draft), "Unsent evidence");
    assert.equal(await node(pin, "selectedOptions[0].text"), extra.name);
    await click("#task-tab-files");
    await click(scope + ".bulk-select");
    await choose(once);
    await deletionPreview(trigger);
    assert(!await exists(keep));
    await click(approve);
    await gone(once);
    await click("#task-tab-log");
    await contains(".task-pin-status", "unavailable");
    assert.equal(await value(draft), "Unsent evidence");
    assert(await disabled(".task-log button[type=submit]"));
    await input(pin, "0");
    const [log] = calls(await captureRequests(async () => {
      await click(".task-log button[type=submit]");
      await wait(async () => await value(draft) === "", "Draft now submitted");
    }), "task_log");
    assert.deepEqual([log.text, log.artifactOwner, log.artifact, log.artifactRevision],
      ["Unsent evidence", root, file.name, "5"]);
  }
}

async function renameFiles(base, api) {
  const project = join(directory, "names");
  await registerProject(api, project, "NAME");
  const owner = await add(api, project, "Store", {});
  const name = "input.txt";
  const file = { project, name };
  const second = { ...file, task: owner };
  await store(api, file, "project");
  const original = await store(api, second, "task");
  await navigate(base + "?" + new URLSearchParams({ project, tab: "files" }));
  await shown(fileRow(owner, name));
  await click(".bulk-select");
  await choose(fileRow(null, name));
  await choose(fileRow(owner, name));
  await waitEnabled(action("edit"));
  await click(action("edit"));
  assert(await disabled(save));
  const firstName = ".bulk-items li:first-child " + rename;
  const lastName = ".bulk-items li:last-child " + rename;
  await input(firstName, "one.txt");
  await press("Enter");
  assert(await visible(dialog) && await disabled(save));
  await input(lastName, "two.txt");
  const update = await checkReview("artifact_update",
    () => store(api, second, "changed", original),
    async () => {
      assert.equal((await api("artifact_show", file)).name, name);
      assert.match(await text(".bulk-latest.changed"), /Saved r/);
    },
    async () => assert.deepEqual([await value(firstName), await value(lastName)], ["one.txt", "two.txt"]));
  assert.deepEqual(update.items.map(row => [row.task, row.name, row.newName]), [[null, name, "one.txt"], [owner, name, "two.txt"]]);
  await shown(fileRow(owner, "two.txt"));
  await choose(fileRow(owner, "two.txt"));
  await waitEnabled(action("edit"));
  await click(action("edit"));
  await input(rename, name);
  // A retired destination conflicts even when the source revision stays the same.
  const conflicts = calls(await captureRequests(async () => {
    for (let attempt = 0; attempt < 2; attempt++) {
      await click(save);
      await contains(dialog, "unused file name");
      await waitEnabled(review);
      assert(await disabled(save));
      await click(review);
      await waitEnabled(save);
    }
  }), "artifact_update");
  assert.equal(conflicts.length, 2);
  assert.notEqual(conflicts[0].requestKey, conflicts[1].requestKey);
  assert.deepEqual(conflicts[1], { ...conflicts[0], requestKey: conflicts[1].requestKey });
  await click(cancel);
  await gone(dialog);
  const retired = "input[name=fileScope][value=retired]";
  await click(retired);
  await shown(fileRow(owner, name));
  assert(await focused(retired));
  await contains(".bulk-count", "0 selected");
  await choose(fileRow(owner, name));
  assert(await disabled(action("edit")));
  const latest = Number(update.items[1].ifRevision);
  const old = fileRow(owner, name);
  const inspection = await captureRequests(async () => {
    await click(old + " [data-revision]");
    await click(old + " summary");
    await contains(old, "Download r" + original.revision);
    await click(old + " .file-name");
    await shown(".file-dialog [data-revision]");
    assert.equal(await text(".file-dialog [data-revision]"), "r" + latest);
    await press("Escape");
    await gone("#modal[open]");
  });
  const reads = calls(inspection, "artifact_show");
  assert(reads.length >= 2 && reads.every(row => row.task === owner && row.revision === String(latest)));
  await deletionPreview(action("delete"));
  assert(!await exists("[name=keepCurrent]"));
  await contains(dialog, "Delete retired history");
  await click(approve);
  await gone(old);
  await shown(fileRow(null, name));
  await click(action("done"));
  await shown(fileRow(owner, "two.txt"));
  assert(!await exists(retired));
  assert(await focused(".bulk-select"));
}

async function archivedAndEmpty(base, api) {
  const project = join(directory, "retired");
  await registerProject(api, project, "OLD");
  const old = { project, name: "old.txt", author: OWNER };
  const first = await store(api, old, "old");
  await api("artifact_remove", { ...old, if_revision: first.revision });
  await navigate(base + "?" + new URLSearchParams({ project }));
  await click(".project-empty a");
  await click(action("retired"));
  const row = fileRow(null, old.name);
  await shown(row);
  await choose(row);
  await deletionPreview(action("delete"));
  await click(approve);
  await contains(".file-empty", "No retired files");
  await click(action("done"));
  await shown(action("retired"));
  assert(await focused(".bulk-select"));
  const task = await add(api, project, "Archived task", {});
  const owned = { ...old, task };
  await store(api, owned, "stored");
  await wait(() => exists(fileRow(task, old.name)), "Stored file appears");
  await api("task_archive", { project, task, archive_disposition: "completed", author: OWNER });
  await click(".bulk-select");
  await choose(fileRow(task, old.name));
  await contains(".bulk-hint", "archived");
  assert(await disabled(action("edit")));
  assert(!await disabled(action("delete")));
  await click(action("archived"));
  await contains(".bulk-count", "0 selected");
  await navigate(base + "?" + new URLSearchParams({ project, filter: "archived" }));
  await click(".bulk-select");
  await choose(".tree " + taskId(task));
  await contains(".bulk-hint", "Archived");
  assert(await disabled(action("edit")));
  await deletionPreview(action("delete"));
  await contains(".bulk-preview", "1 file name");
  await click(cancel);
  await navigate(base + "?" + new URLSearchParams({ project, tproject: project, task, dtab: "files" }));
  await shown("#modal " + fileRow(task, old.name));
  await click("#modal .bulk-select");
  await choose("#modal " + fileRow(task, old.name));
  await deletionPreview("#modal " + action("delete"));
  await click(approve);
  await shown("#modal " + action("retired"));
  assert.equal(await count(".file-row"), 0);
}

async function guardApproval(base, api, project) {
  const trigger = action("delete");
  const page = base + "?" + new URLSearchParams({ project, tab: "files", form: "bulk-delete" });
  const file = { project, name: "delete.txt" };
  const label = fileRow(null, file.name);
  await store(api, file, "delete");
  await navigate(page);
  await shown(label);
  assert(!await exists(dialog));
  await click(".bulk-select");
  await choose(label);
  const requests = await captureRequests(async () => {
    const late = await interceptRequests("*" + methodPath("artifact_delete"), () => "hold");
    try {
      await click(trigger);
      await wait(() => late.held() === 1, "Pending preview");
      await press("Escape");
      await gone(dialog);
      await late.release();
      await frame();
      assert(!await exists(dialog));
    } finally {
      await late.remove();
    }
    await deletionPreview(trigger);
    await session.reload();
    await shown(label);
    assert(!await exists(dialog));
    await click("#project-tab-tasks");
    await shown(".tree");
    await click("#project-tab-files");
    await shown(label);
    await click(".bulk-select");
    await choose(label);
    await deletionPreview(trigger);
    await evaluate("history.back()");
    await gone(dialog);
    await shown(".tree");
    await evaluate("history.forward()");
    await shown(label);
    assert(!await exists(dialog));
  });
  assert(calls(requests, "artifact_delete").every(request => request.dryRun));
  await click(".bulk-select");
  await choose(label);
  await deletionPreview(trigger);
  const unavailable = { fulfill: { status: 503, headers: { "content-type": "text/plain" }, body: "Unavailable" } };
  const offline = await interceptRequests("*" + methodPath("project_status"), () => unavailable);
  try {
    await add(api, project, "Offline probe", {});
    await shown("#banner");
    assert(await disabled(approve));
    await node(approve, "click()");
    assert(await visible(dialog));
  } finally {
    await offline.remove();
  }
  await click(cancel);
  await click("#banner button");
  await waitEnabled(trigger);
  const held = await interceptRequests("*" + methodPath("artifact_delete"), ({ postData }) => {
    if (!JSON.parse(postData).dryRun) return "hold";
  });
  try {
    const lost = await captureRequests(async () => {
      await deletionPreview(trigger);
      await click(approve);
      await wait(() => held.held() === 1, "Issued approval");
      assert(await disabled(approve));
      await node(approve, "click()");
      await held.release(unavailable);
      await contains(dialog, "Reply lost");
      assert(await disabled(approve));
      await click(cancel);
      await gone(label);
    });
    approvedWrite(lost, "artifact_delete");
  } finally {
    await held.remove();
  }

  await store(api, file, "again");
  await shown(label);
  await click(action("clear"));
  await choose(label);
  const pending = await interceptRequests("*" + methodPath("artifact_delete"), ({ postData }) => {
    if (!JSON.parse(postData).dryRun) return { fulfill: { status: 200, headers: { "Content-Type": "application/json" },
      body: js({ project, dryRun: false, tasks: "0", artifacts: "1", versions: "1", cleanupPending: true, snapshot: null }) } };
  });
  try {
    await deletionPreview(trigger);
    await click(approve);
    await gone(dialog);
    await contains("#toasts", "Disk space release is still pending.");
  } finally {
    await pending.remove();
  }
}

async function checkPills(mode, width, scheme) {
  const ratios = await evaluate(`(() => {
    ${CONTRAST_SOURCE}
    const rgb = value => value.match(/\\d+/g).map(Number);
    return [...document.querySelectorAll(".swim-pill-count")].filter(item => item.checkVisibility()).map(item => {
      const { color, opacity } = getComputedStyle(item);
      const back = rgb(getComputedStyle(item.closest("button")).backgroundColor);
      const front = rgb(color).map((value, i) => value * opacity + back[i] * (1 - opacity));
      return contrastRatio(front, back);
    });
  })()`);
  if (width === 390) assert(ratios.length > 1);
  assert(ratios.every(ratio => ratio >= 4.5), "Board count contrast " + js(ratios));
  if (ratios.length) console.log(mode, width, scheme, "board count contrast", ratios.map(ratio => ratio.toFixed(2)).join(", "));
}

async function tapCheckbox(selector) {
  await cdp("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 1 });
  try {
    for (const checked of [false, true]) {
      await node(selector, "scrollIntoView({block:'center'})");
      await frame();
      const point = await evaluate(`(()=>{
        const box=document.querySelector(${js(selector)}).getBoundingClientRect();
        return {x:box.left+4,y:box.top+box.height/2};
      })()`);
      await cdp("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [point] });
      await cdp("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
      await wait(async () => await node(selector + " input", "checked") === checked, "Touch toggles the checkbox");
      assert(!await exists("#modal[open],.flow-hint:popover-open"));
    }
  } finally {
    await cdp("Emulation.setTouchEmulationEnabled", { enabled: false });
  }
}

async function stickySelection(mode, width) {
  assert.equal(await evaluate("document.documentElement.scrollWidth"), width);
  await evaluate("window.scrollTo(0, document.documentElement.scrollHeight / 2)");
  await frame();
  const geometry = await evaluate(`(()=>{
    const bar=document.querySelector(".bulk-bar"),box=bar.getBoundingClientRect();
    const controls=[...document.querySelectorAll(".bulk-bar button,.bulk-check")].filter(c=>c.checkVisibility());
    return {top:box.top,bottom:box.bottom,viewport:innerHeight,min:Math.min(...controls.map(c=>c.getBoundingClientRect().height)),
      sticky:getComputedStyle(bar).position,header:parseFloat(getComputedStyle(bar).getPropertyValue("--top"))};
  })()`);
  const where = mode + " at " + width + " " + js(geometry);
  assert.equal(geometry.sticky, "sticky", where);
  assert(geometry.top >= 0 && geometry.bottom <= geometry.viewport + 1, where);
  if (width <= TOUCH_VIEWPORT_WIDTH) {
    assert(geometry.min >= TOUCH_HEIGHT, where);
    assert(Math.abs(geometry.viewport - geometry.bottom) <= 1, where);
  } else {
    assert(Math.abs(geometry.top - geometry.header) <= 1, where);
  }
}

async function pagingAndLayouts(base, api) {
  const project = join(directory, "pages");
  await registerProject(api, project, "PG");
  const ids = [];
  for (let i = 0; i < 51; i += 1) {
    const status = i === 0 ? "paused" : "planned";
    const title = i < 50 ? "Assignment " + i : "Approve the changes " + "in a long title ".repeat(8);
    ids.push(await add(api, project, title, { status, tags: ["paged"] }));
    await api("artifact_link", { project, name: "sample-" + i, location: "https://example.org/" + i,
      task: ids[0], author: OWNER });
  }
  await navigate(base + "?view=tasks&wtag=paged");
  const first = taskId(ids[0]);
  await shown(first);
  await click(".bulk-select");
  await click(action("visible"));
  await contains(".bulk-count", "50 selected");
  await click('[data-focus="workspace-load-more"]');
  await shown(taskId(ids.at(-1)));
  assert.equal(await count(".bulk-check input:checked"), 50);
  await click(action("clear"));
  await choose(first);
  for (const width of [TOUCH_VIEWPORT_WIDTH, 320]) {
    await session.viewport(width, 844);
    await click(filters);
    await shown(statusFilter);
    await stickySelection("tree with filters", width);
    await click(filters);
  }
  await session.forEachLayout(async ({ width, scheme }) => {
    for (const mode of ["tree", "table", "kanban", "swimlanes"]) {
      await click("[data-task-view=" + mode + "]");
      await frame();
      assert(await node(pick(first), "checked"));
      await stickySelection(mode, width);
      if (mode === "kanban") await checkPills(mode, width, scheme);
      if (width === 390) {
        if (scheme === "light") await tapCheckbox(first + " .bulk-check");
        if (mode === "kanban") {
          await click('.swim-narrow-btn[data-status=planned]');
          await contains(".bulk-hint", "1 hidden");
          assert(await disabled(action("delete")));
          await click(action("drop"));
          await click(action("visible"));
          assert.equal(await count(".bulk-check input:checked"), 50);
          await click(action("clear"));
          await click('.swim-narrow-btn[data-status=""]');
          await choose(first);
        } else if (mode === "swimlanes") {
          const toggle = ".swim-lane .workspace-group-head button.disc";
          await click(toggle);
          await contains(".bulk-hint", "1 hidden");
          assert.equal(await attr(toggle, "aria-expanded"), "false");
          assert(await disabled(action("delete")) && await disabled(action("visible")));
          await click(action("drop"));
          await contains(".bulk-count", "0 selected");
          await click(toggle);
          await click(action("visible"));
          assert.equal(await count(".bulk-check input:checked"), ids.length);
          await click(action("clear"));
          await choose(first);
        }
      }
    }
    await click(action("edit"));
    await input("select[name=status]", "closed");
    await click("input[name=disposition][value=completed]");
    assert(!await disabled(save));
    assert(await node(dialog, "scrollWidth<=document.documentElement.clientWidth"));
    await press("Escape");
    await deletionPreview(action("delete"));
    assert(await node(dialog, "scrollWidth<=document.documentElement.clientWidth"));
    await click(cancel);
  }, { phone: true });
  await navigate(base + "?" + new URLSearchParams({ project, tab: "files" }));
  await shown(".file-row");
  await click(".bulk-select");
  await click(action("visible"));
  await contains(".bulk-count", "50 selected");
  await click(".file-table .panel>.btn");
  await wait(async () => await count(".file-row") === 51, "Second page of files");
  assert.equal(await count(".bulk-check input:checked"), 50);
  await click("input[value=retired]");
  await contains(".file-empty", "No retired files");
  await click("input[value=current]");
  await wait(async () => await count(".file-row") === 50, "Scope switches reset paging");
  await contains(".bulk-count", "0 selected");
  await click(".file-header + .file-row .file-owner button");
  await click("#task-tab-files");
  await click("#modal .bulk-select");
  await click("#modal input[value=retired]");
  await contains("#modal .file-empty", "No retired files");
  await click("#modal .close-x");
  await gone("#modal[open]");
  assert(await node("#view input[value=current]", "checked"), "The project and drawer have independent scopes");
}

async function removedSelection(base, api) {
  const project = join(directory, "removed");
  await registerProject(api, project, "GONE");
  for (const state of ["previewed", "pending", "editing"]) {
    const id = await add(api, project, "Parent", {});
    await add(api, project, "Child", { parent: id });
    await navigate(base + "?" + new URLSearchParams({ project }));
    await shown(".tree " + taskId(id));
    await click(".bulk-select");
    await choose(".tree " + taskId(id));
    const editing = state === "editing";
    const submit = editing ? save : approve;
    const response = await interceptRequests("*" + methodPath("task_delete"), () => state === "pending" ? "hold" : "continue");
    try {
      const requests = await captureRequests(async () => {
        if (editing) {
          await click(action("edit"));
          await input("input[name=addTags]", "draft");
          await waitEnabled(save);
        } else if (state === "pending") {
          await click(action("delete"));
          await wait(() => response.held() === 1, "Deletion preview pending");
        } else {
          await deletionPreview(action("delete"));
          await contains(".bulk-preview", "2 tasks (1 additional descendant)");
        }
        await api("task_delete", { project, author: OWNER, recursive: true, dry_run: false,
          items: [{ task: id, if_revision: (await task(api, project, id)).revision }] });
        await shown(".project-empty");
        await frame();
        assert(await disabled(submit), state + " action enabled after removal");
        await contains(dialog + " [role=alert]", "no longer available");
        await response.release();
        await frame();
        assert(await disabled(submit));
        if (editing) {
          assert.equal(await value("input[name=addTags]"), "draft");
          assert(await node("input[name=addTags]", "readOnly"));
        } else {
          assert.equal(await text(".bulk-preview"), "");
        }
        assert(!await exists(review));
        assert(await focused(cancel));
        await node(submit, "click()");
        await click(cancel);
        await gone(dialog);
        assert(await focused("#view h1"));
      });
      assert(calls(requests, "task_delete").every(request => request.dryRun));
      assert.equal(calls(requests, "task_update_bulk").length, 0);
    } finally {
      await response.remove();
    }
  }
}

async function afterLastTask(base, api, project, lost) {
  const id = await add(api, project, "Only task", {});
  await navigate(base + "?" + new URLSearchParams({ project }));
  await shown(".tree " + taskId(id));
  await click(".bulk-select");
  await choose(".tree " + taskId(id));
  const response = await interceptRequests("*" + methodPath("task_delete"), ({ postData }) => {
    if (!JSON.parse(postData).dryRun) return "hold";
  });
  try {
    const writes = await captureRequests(async () => {
      await deletionPreview(action("delete"));
      await click(approve);
      await wait(() => response.held() === 1, "Last-task deletion receipt pending");
      await shown(".project-empty");
      assert(await disabled(approve));
      if (lost) {
        await response.release({ fulfill: { status: 503, headers: { "Content-Type": "text/plain" }, body: "Unavailable" } });
        await contains(dialog, "Reply lost");
        assert(await disabled(approve));
        await node(approve, "click()");
        await click(cancel);
        await gone(dialog);
        assert(await focused("#view h1"));
      } else {
        await click(cancel);
        await gone(dialog);
        await click(".help-trigger");
        await shown("#modal[data-size=help][open]");
        await response.release();
        await contains("#toasts", "Deleted 1 task.");
        assert(await visible("#modal[data-size=help][open]"));
        await press("Escape");
        await gone("#modal[open]");
      }
    });
    approvedWrite(writes, "task_delete");
  } finally {
    await response.remove();
  }
}

let service;
let failure;
try {
  service = await startDaemon({ binary: resolve(process.argv[2] || "./result/bin/ori"), home: join(directory, "home"),
    port: "0", extraArguments: [], wait, name: "Portal cleanup" });
  const { base, port } = service;
  const api = adminApi(port);
  const project = join(directory, "north");
  const other = join(directory, "south");
  for (const path of [project, other]) await registerProject(api, path, "BULK");
  const root = await add(api, project, "Parent", { tags: ["old"] });
  const child = await add(api, project, "Child", { parent: root });
  const second = await add(api, project, "Second", {});
  assert.equal(await add(api, other, "Other parent", {}), root);
  await session.start();
  await taskSelection(base, api, project, other, root, child, second);
  await editTasks(base, api, project, root, second);
  await removedSelection(base, api);
  await prune(base, api, false);
  await prune(base, api, true);
  await renameFiles(base, api);
  await archivedAndEmpty(base, api);
  await guardApproval(base, api, other);
  await pagingAndLayouts(base, api);
  console.log("Verified paging, independent file scopes and active and inactive board counts in six layouts.");
  await deleteTasks(base, api, project, root, child, second);
  await afterLastTask(base, api, project, true);
  await afterLastTask(base, api, project, false);
  await retryEdit(base, api);
  console.log("Verified request keys after lost replies, changed edits and rename conflicts.");
  assert.deepEqual(session.errors, []);
  console.log("Verified cleanup selection, atomic edits, preview and approval on the served portal.");
} catch (error) {
  failure = error;
  throw error;
} finally {
  await finishSuite(session, failure, [() => stopProcess(service?.daemon, "SIGINT"),
    () => rm(directory, { recursive: true, force: true })]);
}
