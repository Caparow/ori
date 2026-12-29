import { readListPages } from "/admin/paging.js";

const MARK_LENGTH = 2;
const OVERVIEW_LIMIT = 100;
const FLOW_LIMIT = 200;
const START_RETRY_MS = 1000;
const EVENTS = "/admin/api/events";

/** Shortest path suffix that no other registered project shares. */
function projectNames(paths) {
  const suffixes = (path) => {
    const parts = path.split("/").filter(Boolean);
    return parts.map((_, index) => parts.slice(-index - 1).join("/"));
  };
  const counts = new Map();
  for (const suffix of paths.flatMap(suffixes)) counts.set(suffix, (counts.get(suffix) ?? 0) + 1);
  return new Map(paths.map((path) => [path, suffixes(path).find((s) => counts.get(s) === 1) ?? path]));
}

function projectMark(path, summaries, names) {
  const row = summaries.get(path);
  const key = row?.key ?? row?.default_key;
  if (key != null) return key.slice(0, MARK_LENGTH);
  const label = (names.get(path) ?? path).split("/").at(-1);
  const words = label.split(/[^\p{L}\p{N}]+/u).filter(Boolean);
  if (!words.length) return Array.from(label).slice(0, MARK_LENGTH).join("");
  return (words.length > 1 ? words[0][0] + words[1][0] : words[0].slice(0, MARK_LENGTH)).toUpperCase();
}

export function createLive(window, api, clock, { refresh, statusChanged, interactionIdle, ready, failed, showVectors }) {
  const connection = {
    overview: null,
    names: new Map(),
    summaries: new Map(),
    eventsOpen: false,
    fetchOk: true,
    lossSeen: false,
    lastData: null,
    settings: null,
    starting: false,
    startTimer: 0,
    startChanges: new Set(),
    generations: new Map(),
    events: null,
  };
  const online = () => connection.eventsOpen && connection.fetchOk;
  const listeners = new Set();
  let reported = online();

  function reportStatus(lost) {
    statusChanged(lost);
    if (reported === online()) return;
    reported = online();
    for (const listener of listeners) listener();
  }

  async function retryConnection() {
    if (connection.overview === null) {
      if (!connection.eventsOpen) watch();
      await start();
      return;
    }
    if (!connection.eventsOpen) watch();
    await refresh(null, true);
  }

  /** The shared reads of the views; flows holds the active flows in list order. */
  async function fetchOverview() {
    const [status, settings] = await Promise.all([
      api.call("project_status", { all: true, limit: OVERVIEW_LIMIT }), connection.settings ?? api.settings(),
    ]);
    connection.settings = settings;
    showVectors(settings);
    const flows = await readListPages(api, "flow_list", { all: true, state: "active", limit: FLOW_LIMIT }, Infinity, () => true);
    return Object.freeze({ status, settings, flows: flows.items, flowUnavailable: flows.unavailable });
  }

  function offline() {
    connection.settings = null;
    connection.fetchOk = false;
    connection.lossSeen = true;
    reportStatus(true);
  }

  /** Apply a fetched overview; false when the fetch could not reach the daemon. */
  async function loadOverview() {
    let overview;
    try {
      overview = await fetchOverview();
    } catch (error) {
      if (!api.isUnreachable(error)) throw error;
      offline();
      return false;
    }
    connection.fetchOk = true;
    connection.overview = overview;
    connection.lastData = clock.date(clock.now()).toISOString();
    connection.names = projectNames(overview.status.projects.map((row) => row.project));
    connection.summaries = new Map(overview.status.projects.map((row) => [row.project, row]));
    reportStatus(false);
    return true;
  }

  function onSnapshot(rows) {
    connection.eventsOpen = true;
    connection.settings = null;
    connection.generations = new Map(rows.filter((row) => "generation" in row).map((row) => [row.project, row.generation]));
    if (connection.overview !== null) {
      reportStatus(false);
      refresh(null, true);
      return;
    }
    start();
  }

  /** The first overview renders the recorded route. An unreachable daemon waits for the next snapshot; any other failure is shown and retried. */
  async function start() {
    if (connection.starting) return;
    connection.starting = true;
    window.clearTimeout(connection.startTimer);
    connection.startChanges.clear();
    let loaded = false;
    try {
      loaded = await loadOverview();
      if (loaded) await interactionIdle();
    } catch (error) {
      failed(error);
      connection.startTimer = window.setTimeout(start, START_RETRY_MS);
    } finally {
      connection.starting = false;
    }
    if (!loaded) return;
    ready();
    if (connection.startChanges.size) refresh(new Set(connection.startChanges), false);
  }

  function onChange({ project, generation }) {
    if (connection.generations.get(project) === generation) return;
    connection.generations.set(project, generation);
    if (connection.overview === null) connection.startChanges.add(project);
    else refresh(new Set([project]), false);
  }

  function watch() {
    connection.events?.close();
    const events = new window.EventSource(EVENTS);
    connection.events = events;
    events.addEventListener("open", () => {
      if (connection.events !== events) return;
      connection.eventsOpen = true;
      reportStatus(false);
    });
    events.addEventListener("snapshot", (event) => {
      if (connection.events === events) onSnapshot(JSON.parse(event.data).projects);
    });
    events.addEventListener("change", (event) => {
      if (connection.events === events) onChange(JSON.parse(event.data));
    });
    events.addEventListener("unavailable", () => {
      if (connection.events === events && connection.overview !== null) refresh(null, false);
    });
    events.addEventListener("error", () => {
      if (connection.events !== events) return;
      connection.eventsOpen = false;
      connection.lossSeen = true;
      reportStatus(true);
    });
  }

  return {
    loadOverview, offline, retryConnection, watch, disconnect: () => connection.events?.close(),
    overview: () => connection.overview,
    online,
    onStatus(listener) {
      listeners.add(listener);
      return () => listeners.delete(listener);
    },
    lossSeen: () => connection.lossSeen,
    lastData: () => connection.lastData,
    name: (path) => connection.names.get(path) ?? path,
    key: (path) => connection.summaries.get(path)?.key ?? null,
    mark: (path) => projectMark(path, connection.summaries, connection.names),
  };
}
