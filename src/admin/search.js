import { routeTags, tagPicker, button, CURSOR_STALE, dialogHead, el, flowMark, ico, INPUT_DEBOUNCE_MS, inputWithClear, operationError, plural, STALE_RESTARTS, statusChip, taskFlow, WORK_TAB } from "/admin/dom.js";

const MODES = Object.freeze({
  ranked: "Best match", exact: "Exact text", regex: "Pattern", semantic: "Similar meaning",
});
const FACETS = Object.freeze({ stype: "Type", sstatus: "Status", sfield: "Field", stag: "Tag" });
const FIELDS = Object.freeze({
  title: "Titles", description: "Descriptions", requirements: "Requirements", tag: "Tags", note: "Notes",
  log: "Logs", question: "Decisions", file: "Files",
});
const FIELD_ARGUMENTS = Object.freeze({
  question: "question,option,answer,reason",
  file: "name,filename,file",
});
const PROJECT = "project";
const ALL = "all";
const RANKED = "ranked";
const SEMANTIC = "semantic";
const SEARCH = "search";
const QUERY = "search_query";
const FILE = "file";
const DECISION = "decision";
const KBD = "kbd";
const TASK_SHOW = "task_show";
const UNAVAILABLE = "unavailable";
const PAGE_SIZE = 20;
const SNIPPET_LIMIT = 3;
const RESULTS_ID = "search-results";
const SEMANTIC_FIX_ID = "search-semantic-fix";
const HIT = ".search-hit";
const OPEN_NEW_TAB = "(opens in a new tab)";
const PHONE_QUERY = "(max-width: 760px)";
const PLACEHOLDER = "Search tasks, decisions, notes, logs and stored files";
const PHONE_PLACEHOLDER = "Search tasks, notes, logs, files";
const MANAGED_STORAGE_KEY = /^storage\/[0-9a-f]{64}\//;

const CLOSED = Object.freeze({ hidden: "Hide closed", shown: "Show closed", archived: "Show archived" });
const SUGGESTION_LIMIT = 5;
const LOG_TAB = "log";
const SHOWN = "shown";
const HIDDEN = "hidden";
const CLOSED_STATUS = "closed";
const FILTER_NOUN = "type, status, field and tag filters";

function noMatchHint(closed) {
  const clear = "clear the " + FILTER_NOUN + ".";
  if (closed === "hidden") return " Try Show closed or Show archived, or " + clear;
  return closed === SHOWN ? " Try Show archived or " + clear : " Try " + clear.replace("clear", "clearing");
}

function closedState(params) {
  return params.sclosed === "hidden" || params.sclosed === "archived" ? params.sclosed : SHOWN;
}

function searchState(route, facets) {
  const params = route.search;
  return {
    query: params.search,
    project: route.project,
    scope: route.project === null || params.sscope === ALL ? ALL : PROJECT,
    mode: Object.hasOwn(MODES, params.mode) ? params.mode : RANKED,
    closed: closedState(params),
    values: { stag: routeTags(params.stag), ...Object.fromEntries(Object.entries(facets).map(([key, options]) =>
      [key, (params[key] ?? "").split(",").filter((value) => Object.hasOwn(options, value))])) },
  };
}

function tagScope(state) {
  return {
    ...(state.scope === ALL ? { all: true } : { project: state.project }),
    active_only: state.closed === HIDDEN,
    ...(state.closed === SHOWN ? { archived: false } : {}),
  };
}

function queryArgs(state) {
  const { stype, sstatus, sfield, stag } = state.values;
  const field = [...new Set(sfield.flatMap((key) => (FIELD_ARGUMENTS[key] ?? key).split(",")))];
  return {
    text: state.query.trim(), mode: state.mode, verbose: true, limit: PAGE_SIZE,
    ...tagScope(state),
    ...(stype.length ? { type: stype } : {}),
    ...(sstatus.length ? { status: sstatus } : {}),
    ...(field.length ? { field } : {}),
    ...(stag.length ? { tag: stag } : {}),
  };
}

function resultHref(ui, tab, dialog) {
  return ui.router.href({ view: PROJECT, project: dialog.project, tab, dialog, form: null, search: null, filters: {} });
}

function newTabIcon() {
  return el("span", { class: "search-new-tab", "aria-hidden": "true" }, ico("external"));
}

function linkEnd(chip) {
  return el("span", { class: "search-hit-end" }, chip, newTabIcon(),
    el("span", { class: "sr" }, OPEN_NEW_TAB));
}

function markedSnippet(root, hit) {
  // The daemon counts UTF-8 bytes; decoding each span keeps offsets correct after multibyte characters.
  const browser = root.ownerDocument.defaultView;
  const bytes = new browser.TextEncoder().encode(hit.snippet);
  const decoder = new browser.TextDecoder("utf-8", { ignoreBOM: true });
  const parts = hit.snippet_truncated_start ? ["…"] : [];
  let from = 0;
  for (const { start_byte, end_byte } of hit.highlights) {
    parts.push(decoder.decode(bytes.subarray(from, start_byte)),
      el("mark", {}, decoder.decode(bytes.subarray(start_byte, end_byte))));
    from = end_byte;
  }
  parts.push(decoder.decode(bytes.subarray(from)));
  if (hit.snippet_truncated_end) parts.push("…");
  if (root.dataset.mode === RANKED) {
    for (let i = 0; i < parts.length; i++) {
      if (typeof parts[i] === "string") parts[i] = parts[i].replace(/(^|\n)#{1,6}\s+|\*\*|`+/g, "$1");
    }
  }
  return parts;
}

function snippets(root, hits, task) {
  let visible = hits.filter((hit) => hit.field !== "location" || !MANAGED_STORAGE_KEY.test(hit.location));
  if (!task) {
    const hasOther = visible.some((hit) => hit.field !== "name" && hit.field !== "filename");
    const seenNames = new Set();
    visible = visible.filter((hit) => {
      if (hit.field !== "name" && hit.field !== "filename") return true;
      if (hasOther && hit.snippet === hit.artifact) return false;
      if (seenNames.has(hit.snippet)) return false;
      seenNames.add(hit.snippet);
      return true;
    });
  }
  const parts = visible.slice(0, SNIPPET_LIMIT).map((hit) => {
    const systemField = hit.field === "session" || hit.field === "working_revision";
    const label = hit.field === FILE ? "Line " + hit.line : hit.source_label;
    return el("span", { class: "search-snippet", "data-field": hit.field },
      el("b", { class: "faint" }, label), systemField ? null : el("span", {}, markedSnippet(root, hit)));
  });
  const remaining = visible.length - SNIPPET_LIMIT;
  if (remaining > 0) parts.push(el("span", { class: "search-more-matches" },
    remaining + " more " + plural(remaining, "match", "matches") + (task ? " in this task" : "")));
  return parts;
}

function fileResult(ui, root, hits) {
  const hit = hits[0];
  const { project, artifact, task_id } = hit;
  const href = resultHref(ui, "files", { kind: "artifact", project, name: artifact, task: task_id });
  return el("a", {
    class: "search-hit search-file-hit", href, target: "_blank", rel: "noopener",
    "data-focus": href, "data-project": project, "data-task-id": task_id, "data-artifact": artifact,
  },
  el("span", { class: "search-hit-title" },
    el("span", { class: "search-file-kind", "aria-hidden": "true" },
      hit.location && !MANAGED_STORAGE_KEY.test(hit.location) ? "Linked" : "Stored"),
    el("span", { class: "id" }, artifact), hit.revision ? el("span", { class: "id" }, "r", hit.revision) : null),
  linkEnd(null),
  el("span", { class: "search-where" }, task_id === null
    ? "Project file in " + ui.projects.name(project) : "File on " + task_id),
  snippets(root, hits, false));
}

function taskFlowMark(ui, hits, decision) {
  return decision ? null : flowMark(ui.vocabulary.flows, taskFlow(hits[0]));
}

function taskResult(ui, root, group, ancestors) {
  const { project, task_id, task_title, task_status, task_type, task_archived } = group.task;
  const decision = task_type === DECISION;
  const dialog = decision ? { kind: DECISION, project, id: task_id }
    : { kind: "task", project, id: task_id, tab: group.hits[0].field === LOG_TAB ? LOG_TAB : WORK_TAB };
  const href = resultHref(ui, decision ? "decisions" : "tasks", dialog);
  return el("div", { class: "search-task-group", "data-project": project, "data-task-id": task_id },
    el("a", { class: "search-hit", href, target: "_blank", rel: "noopener", "data-focus": href },
      el("span", { class: "search-hit-title" }, el("span", { class: "id" }, task_id), taskFlowMark(ui, group.hits, decision), task_title),
      linkEnd(task_archived ? el("span", { class: "chip chip-archived" }, "Archived")
        : statusChip(ui.vocabulary, { status: task_status, type: task_type, resolution: null })),
      el("span", { class: "search-where" }, [ui.projects.name(project), ...ancestors].join(" / ")),
      snippets(root, group.hits, true)),
    );
}

function groupHits(items) {
  const tasks = new Map();
  const files = new Map();
  for (const hit of items) {
    if (hit.artifact !== null) {
      const key = JSON.stringify([hit.project, hit.task_id, hit.artifact]);
      if (!files.has(key)) files.set(key, []);
      files.get(key).push(hit);
    } else {
      const key = JSON.stringify([hit.project, hit.task_id]);
      if (!tasks.has(key)) tasks.set(key, { task: hit, hits: [] });
      tasks.get(key).hits.push(hit);
    }
  }
  return { tasks, files };
}

async function taskPath(ui, hit) {
  try {
    const task = await ui.api.call(TASK_SHOW, { project: hit.project, task: hit.task_id });
    return [
      ...(task.ancestors_omitted > 0
        ? ["… " + task.ancestors_omitted + plural(task.ancestors_omitted, " level", " levels")]
        : []),
      ...task.ancestors.map(({ title }) => title),
    ];
  } catch (error) {
    if (!ui.api.isNotFound(error)) throw error;
    return [];
  }
}

function coverageNotices(ui, coverage, unavailable) {
  const counted = unavailable > 0
    ? [el("div", { class: "search-unavailable", role: "status" }, "Unavailable sources: " + unavailable)] : [];
  return counted.concat(coverage.flatMap((row) => {
    const name = ui.projects.name(row.project);
    if (row.state === UNAVAILABLE) {
      return [el("div", { class: "search-read-error readerr", role: "status", "data-project": row.project },
        el("span", {}, el("b", {}, name), " could not be searched: ", row.error.message, " ", row.error.fix))];
    }
    return row.partial ? [el("div", {
      class: "search-partial", role: "status", "data-project": row.project,
    }, name + " is still indexing; results may be incomplete.")] : [];
  }));
}

export function openSearch(ui, host, params) {
  const facets = { stype: ui.vocabulary.kinds, sstatus: ui.vocabulary.status, sfield: FIELDS };
  let state = searchState({ ...ui.router.route(), search: params }, facets);
  let facet = null;
  let openTags = null;
  let semanticHelp = null;
  let settings = null;
  let items = new Map();
  let paths = new Map();
  let coverage = [];
  let unavailableSources = 0;
  let cursor = null;
  let stale = false;
  let failure = null;
  let loading = false;
  let sequence = 0;
  let timer = null;

  const close = () => ui.dialogs.close();
  const root = el("div", { class: "search-dialog dlg-frame", "data-dialog": SEARCH, onKeydown: moveFocus });
  const win = root.ownerDocument.defaultView;
  const phone = win.matchMedia(PHONE_QUERY);
  const input = el("input", {
    type: "text", "aria-label": "Search", "aria-controls": RESULTS_ID, "data-focus": "search-query",
    placeholder: phone.matches ? PHONE_PLACEHOLDER : PLACEHOLDER, autocomplete: "off",
    value: state.query, autofocus: true,
    onInput: () => change({ search: input.value }, true),
  });
  const syncPlaceholder = () => {
    input.placeholder = phone.matches ? PHONE_PLACEHOLDER : PLACEHOLDER;
  };
  phone.addEventListener("change", syncPlaceholder);
  const bar = dialogHead("Search", null, close, { hideTitle: true });
  const title = bar.querySelector(".dlg-title");
  const query = inputWithClear(input, () => change({ search: "" }, true),
    { searchIcon: true, extraClass: "search-input-wrap" });
  const matchCount = el("span", { class: "count-neutral" });
  const engine = el("span", { class: "search-engine" });
  title.prepend(query.wrap, matchCount);
  const closeButton = title.querySelector(".close-x");
  closeButton.replaceChildren(el(KBD, { class: KBD }, "Esc"));
  const controls = el("div", { class: "search-options" });
  const facetPanel = el("div", { class: "search-facet", id: "search-facet", hidden: true });
  const notices = el("div", { class: "search-notices" });
  const results = el("div", { class: "search-results", id: RESULTS_ID });
  const foot = el("div", { class: "search-footer" },
    el("span", {}, "↗ Results open in a new tab"),
    el("span", {}, "↑ ↓ navigate · ↵ open · Esc close"), engine);
  root.append(bar, el("div", { class: "search-filters" }, controls, facetPanel, notices), results, foot);
  drawControls();
  drawResults();
  host.show(root, { size: SEARCH });
  function change(changes, replace) {
    const route = ui.router.route();
    const search = { ...route.search, ...changes };
    if (!search.stag) delete search.stag;
    if (!ui.router.go({ ...route, search }, { replace })) {
      input.value = state.query;
    }
  }

  function moveFocus(event) {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    const hits = [...results.querySelectorAll(HIT)];
    if (!hits.length) return;
    const index = hits.indexOf(root.ownerDocument.activeElement);
    const next = event.key === "ArrowDown" ? Math.min(index + 1, hits.length - 1) : index - 1;
    event.preventDefault();
    (hits[next] ?? input).focus();
  }

  function preserveFocus(containers, draw, fallback) {
    const active = root.ownerDocument.activeElement;
    if (!containers.some((container) => container.contains(active))) {
      draw();
      return;
    }
    const key = active.dataset.focus;
    draw();
    const restored = containers.flatMap((container) => [...container.querySelectorAll("[data-focus]")])
      .find((node) => node.dataset.focus === key && !node.disabled);
    (restored ?? fallback).focus();
  }

  function action(label, key, callback, props) {
    return el("button", { type: "button", "data-focus": "search-" + key, onClick: callback, ...props }, label);
  }

  function drawControls() {
    preserveFocus([controls, facetPanel], () => {
      const scopeButton = (key, label) => action(label, "scope-" + key,
        () => change({ sscope: key }, false), { "aria-pressed": String(state.scope === key) });
      const scope = state.project === null
        ? el("span", { class: "hint search-scope-note" }, "Searching all projects")
        : el("div", { class: "seg", role: "group", "aria-label": "Scope" },
          scopeButton(PROJECT, "In " + ui.projects.name(state.project)),
          scopeButton(ALL, "All projects"));
      const semanticOff = settings?.semantic_search === false;
      const showFix = semanticOff && (semanticHelp ?? state.mode === SEMANTIC);
      const modes = el("div", { class: "seg search-modes", role: "group", "aria-label": "Match" },
        Object.entries(MODES).map(([key, label]) => {
          const unavailable = key === SEMANTIC && semanticOff;
          return action(label, key, () => {
            if (!unavailable) return change({ mode: key }, false);
            semanticHelp = true;
            drawControls();
          }, {
            "aria-pressed": String(state.mode === key),
            disabled: key === SEMANTIC && settings === null,
            "aria-disabled": unavailable ? "true" : null,
            "aria-describedby": unavailable ? SEMANTIC_FIX_ID : null,
          });
        }));
      const chips = Object.entries(FACETS).map(([key, label]) => {
        const chosen = state.values[key];
        const suffix = chosen.length === 1 ? (key === "stag" ? "#" + chosen[0] : facets[key][chosen[0]]) : chosen.length;
        return action(chosen.length ? label + ": " + suffix : label, key, () => {
          facet = facet === key ? null : key;
          drawControls();
        }, { class: "filter-chip", "aria-pressed": String(chosen.length > 0),
          "aria-expanded": String(facet === key), "aria-controls": facetPanel.id });
      });
      const closed = el("div", { class: "seg", role: "group", "aria-label": "Closed and archived" },
        Object.entries(CLOSED).map(([key, label]) => action(label, "closed-" + key, () => change({
          sclosed: key === SHOWN ? "" : key,
          ...key === HIDDEN ? { sstatus: state.values.sstatus.filter((value) => value !== CLOSED_STATUS).join(",") } : {},
        }, false), { "aria-pressed": String(state.closed === key) })));
      const modified = Object.values(state.values).some((values) => values.length) || state.closed !== SHOWN;
      const clear = modified ? action("Clear", "clear-filters",
        () => change({ stype: "", sstatus: "", sfield: "", stag: "", sclosed: "" }, false), { class: "link-btn" }) : null;
      const semanticInfo = semanticOff
        ? action(ico("help"), "semantic-info", () => {
          semanticHelp = !showFix;
          drawControls();
        }, {
          class: "search-semantic-info",
          "aria-label": "Why Similar meaning is off",
          title: "Why Similar meaning is off",
          "aria-expanded": String(showFix),
          "aria-controls": SEMANTIC_FIX_ID,
          "aria-describedby": showFix ? SEMANTIC_FIX_ID : null,
        })
        : null;
      const modeGroup = semanticInfo === null ? modes
        : el("div", { class: "search-mode-group" }, modes, semanticInfo);
      const fix = semanticOff
        ? el("p", { class: "search-settings-fix", id: SEMANTIC_FIX_ID, role: "status" }, "Similar meaning is off. ",
          settings.semantic_fix.split("`").map((part, index) => index % 2 ? el("code", {}, part) : part))
        : null;
      controls.replaceChildren(modeGroup, scope, el("div", { class: "search-filter-group" }, chips, closed, clear),
        el("div", { hidden: !showFix, class: "search-settings" }, fix));
      facetPanel.hidden = facet === null;
      if (facet !== "stag") openTags = null;
      if (facet === null) {
        facetPanel.replaceChildren();
        return;
      }
      const selected = state.values[facet];
      if (facet === "stag") {
        const scope = tagScope(state);
        const key = JSON.stringify(scope);
        if (openTags?.key === key) {
          openTags.picker.update(selected);
        } else {
          const picker = tagPicker(ui, scope, selected, tags => change({ stag: tags.join(",") }, false), true);
          openTags = { key, picker };
          facetPanel.replaceChildren(picker.el);
        }
        return;
      }
      const options = Object.entries(facets[facet]).map(([key, label]) => {
        const pressed = selected.includes(key);
        return action(label, facet + "-" + key, () => {
          const values = pressed ? selected.filter((value) => value !== key) : [...selected, key];
          const showsClosed = facet === "sstatus" && !pressed && key === CLOSED_STATUS && state.closed === HIDDEN;
          change({ [facet]: values.join(","), ...showsClosed ? { sclosed: "" } : {} }, false);
        }, { class: "filter-chip", "aria-pressed": String(pressed) });
      });
      const label = el("span", { class: "search-facet-label" }, FACETS[facet]);
      if (selected.length) options.push(action("Clear", "facet-clear", () => change({ [facet]: "" }, false),
        { class: "link-btn" }));
      facetPanel.replaceChildren(label, ...options);
    }, input);
  }

  function emptyResult() {
    const hasFilters = Object.values(state.values).some((values) => values.length);
    return el("p", { class: "search-message muted" }, "No matches for “" + state.query.trim() + "”",
      state.scope === PROJECT ? " in " + ui.projects.name(state.project) : null, ".",
      noMatchHint(state.closed),
      state.scope === PROJECT ? [" ", action("Search all projects", "expand-scope",
        () => change({ sscope: ALL }, false), { class: "link-btn" })] : null,
      hasFilters ? [" ", action("Clear filters", "clear", () => change({ stype: "", sstatus: "", sfield: "", stag: "" }, false),
        { class: "link-btn" })] : null);
  }

  function drawResults() {
    preserveFocus([results], () => {
      root.dataset.mode = state.mode;
      const { tasks, files } = groupHits(items.values());
      const listed = tasks.size + files.size;
      matchCount.textContent = listed + (cursor ? "+ matches" : listed === 1 ? " match" : " matches");
      matchCount.hidden = !state.query.trim();
      engine.textContent = MODES[state.mode];
      notices.replaceChildren(...coverageNotices(ui, coverage, unavailableSources));
      const pending = timer !== null || loading || (settings === null && Boolean(state.query.trim()));
      results.setAttribute("aria-busy", String(pending));
      if (!state.query.trim()) {
        results.replaceChildren(el("p", { class: "search-message muted" },
          "Search by ID, title, notes, logs or stored file contents. One result per task; matched fields are listed under it."),
          el("div", { class: "search-suggestions" }, ui.projects.paths().slice(0, SUGGESTION_LIMIT).map((path) => {
            const term = ui.projects.key(path) ?? ui.projects.name(path);
            return button(term, () => {
              change({ search: term }, true);
              input.focus();
            }, "filter-chip");
          })));
        return;
      }
      const groups = [...tasks].map(([key, group]) => taskResult(ui, root, group, paths.get(key)));
      const projectFiles = files.size ? el("section", { class: "search-project-files", "aria-label": "Stored and linked files" },
        el("h3", { class: "search-heading" }, "Stored & linked files · ", files.size), [...files.values()].map((hits) => fileResult(ui, root, hits))) : null;
      const paging = stale
        ? el("div", { class: "search-partial search-stale", role: "status" },
          el("span", {}, "The results changed while you were paging."),
          action("Restart search", "restart", () => restart(false), { class: "btn small" }))
        : cursor !== null ? el("div", { class: "search-paging" },
          action("Load more results", "more", () => load(cursor), {
            class: "btn small", "aria-disabled": String(loading),
          }))
        : items.size && !failure ? el("p", { class: "search-end" }, "No more results.") : null;
      const disabled = state.mode === SEMANTIC && settings?.semantic_search === false;
      const empty = !items.size && failure === null && cursor === null && !disabled;
      results.replaceChildren(...[
        failure === null ? null : operationError("Ori could not search.", failure),
        empty && pending ? el("p", { class: "search-message muted", role: "status" }, "Searching…") : null,
        empty && !pending ? emptyResult() : null,
        el("div", { "data-list": "items" }, tasks.size ? el("h3", { class: "search-heading" }, "Tasks & decisions · ", tasks.size) : null, groups), projectFiles, paging,
      ].filter(Boolean));
    }, input);
  }

  async function request(args, next) {
    for (let restartCount = 0; ; restartCount += 1) {
      try {
        return await ui.api.call(QUERY, next === null ? args : { ...args, cursor: next });
      } catch (error) {
        if (next !== null || restartCount === STALE_RESTARTS || !ui.api.isError(error, CURSOR_STALE)) throw error;
      }
    }
  }

  async function load(next) {
    if (loading || !state.query.trim() || settings === null ||
        (state.mode === SEMANTIC && !settings.semantic_search)) return;
    const version = sequence;
    const isCurrent = () => version === sequence && root.isConnected;
    loading = true;
    failure = null;
    drawResults();
    try {
      const page = await request(queryArgs(state), next);
      if (!isCurrent()) return;
      const incoming = groupHits(page.items);
      const missing = [...incoming.tasks].filter(([key]) => !paths.has(key));
      const resolved = await Promise.all(missing.map(async ([key, group]) => [key, await taskPath(ui, group.task)]));
      if (!isCurrent()) return;
      for (const [key, path] of resolved) paths.set(key, path);
      for (const hit of page.items) items.set(hit.hit, hit);
      coverage = page.coverage;
      unavailableSources = page.unavailable_count;
      cursor = page.next_cursor;
    } catch (error) {
      if (!ui.api.isError(error, null)) throw error;
      if (!isCurrent()) return;
      if (next !== null && ui.api.isError(error, CURSOR_STALE)) stale = true;
      else failure = error;
    } finally {
      if (isCurrent()) {
        loading = false;
        drawResults();
      }
    }
  }

  function cancel() {
    win.clearTimeout(timer);
    timer = null;
    sequence += 1;
  }

  function restart(debounce) {
    cancel();
    items = new Map();
    paths = new Map();
    coverage = [];
    unavailableSources = 0;
    cursor = null;
    stale = false;
    failure = null;
    loading = false;
    results.scrollTop = 0;
    if (debounce && state.query.trim() && !(state.mode === SEMANTIC && settings?.semantic_search === false)) {
      timer = win.setTimeout(() => {
        timer = null;
        load(null);
      }, INPUT_DEBOUNCE_MS);
    }
    if (timer !== null || settings === null || !state.query.trim() || (state.mode === SEMANTIC && !settings.semantic_search)) drawResults();
    else load(null);
  }

  return {
    dispose() {
      cancel();
      phone.removeEventListener("change", syncPlaceholder);
    },
    update(route) {
      const next = searchState(route, facets);
      if (JSON.stringify(state) === JSON.stringify(next)) return true;
      if (next.project !== state.project || next.mode !== state.mode) semanticHelp = null;
      const typed = input.value === next.query && next.query !== state.query;
      state = next;
      if (input.value !== state.query) input.value = state.query;
      query.sync();
      drawControls();
      restart(typed);
      return true;
    },
    async refresh(change) {
      const current = await ui.api.settings();
      if (!change.canApply()) return;
      const changed = settings === null || current.semantic_search !== settings.semantic_search ||
        current.semantic_fix !== settings.semantic_fix;
      settings = current;
      if (changed) {
        drawControls();
        if (timer === null || (state.mode === SEMANTIC && !settings.semantic_search)) restart(false);
      }
    },
  };
}
