import * as api from "../../api/browser.mjs";

const PREVIEW_BYTES = 65536;
const TIMEOUT_MS = 30000;
const DOWNLOAD = "/admin/api/artifacts/download";
const EXPORT = "/admin/api/tasks/export";
const EXPORT_NAMES = Object.freeze({ summary: "ori-summary.md", handoff: "ori-handoff.zip", snapshot: "ori-snapshot.zip" });
const COMPLETE = 200;
/** The one spelling of the code for a daemon that cannot be reached. */
const DAEMON_UNREACHABLE = "daemon_unreachable";
/** The banner's sentence; also the reason a write is refused while the daemon cannot be reached. */
export const DAEMON_UNREACHABLE_MESSAGE = "Ori daemon is not reachable.";
const DAEMON_UNREACHABLE_FIX = "Start it with ori serve; this page reconnects on its own.";
/** The status of an error raised before any HTTP response exists. */
const NO_RESPONSE_STATUS = 0;
const WRITE_TOOLS = Object.freeze(["task_add", "task_update", "task_answer", "task_note", "task_log", "task_archive",
  "task_move", "task_link", "task_unlink", "task_reopen", "project_add", "artifact_add", "artifact_remove",
  "task_update_bulk", "task_delete", "artifact_update", "artifact_delete", "flow_start_pass", "flow_pass_advance"]);
const INTERNAL = "internal";
const SERVICE_UNAVAILABLE = 503;
const NOT_FOUND = "not_found";
const NOT_FOUND_STATUS = 404;
const CONFLICT = "conflict";
const CONFLICT_STATUS = 409;
const WORKSPACE_READS = Object.freeze(["project_status", "flow_list", "task_list", "task_decisions"]);

// Generated from Operation.fields by portal_text_changes_follow_the_operation_catalog.
const TEXT_CHANGES = Object.freeze({
  taskAdd: "next assignee position prUrl",
  taskUpdate: "lens verdict revisionReviewed assignee next position prUrl",
  taskUpdateBulk: "assignee",
  taskReopen: "next",
  flowStartPass: "deadline",
  flowPause: "next",
  flowAwait: "next",
  flowBudgetAdopt: "deadline",
  flowPassFinish: "next",
  flowPassAdvance: "next",
});

/** A refused or failed request: the daemon's envelope {code, message, fix, detail} and the HTTP status. */
class ApiError extends Error {
  constructor({ code, message, fix, detail }, status) {
    super(message);
    this.name = "ApiError";
    this.code = code;
    this.fix = fix;
    this.detail = detail;
    this.status = status;
  }
}

export function isWorkspaceConflict(error) {
  return error instanceof ApiError && error.workspaceConflict === true;
}

/**
 * @typedef {{project: string, format: "summary"|"handoff"|"snapshot", items: {task:string, if_revision:number}[]}} ExportRequest
 * @typedef {{call(name: string, args: object): Promise<object>, isError(value: unknown, code: string|null): boolean,
 *   isUnreachable(value: unknown): boolean, isNotFound(value: unknown): boolean, notFound(message: string): ApiError,
 *   exportTasks(request: ExportRequest, signal: AbortSignal, onDownload: (length:number, filename:string) => void): Promise<Blob>,
 *   blockWrites(blocked: boolean): void,
 *   preview(url: string, size: number): Promise<{bytes: ArrayBuffer, truncated: boolean}>,
 *   downloadUrl(scope: {project: string, task: string|null}, name: string, revision: number): string,
 *   settings(): Promise<{semantic_search: boolean, semantic_fix: string|null}>}} Api
 */

function camel(name) {
  return name.replace(/_(.)/g, (_, c) => c.toUpperCase());
}

function requestBody(method, args, In) {
  const input = {};
  const changes = TEXT_CHANGES[method]?.split(" ");
  for (const [key, value] of Object.entries(args)) {
    const field = camel(key);
    if (method === "taskAnswer" && field === "answer") {
      input.answer = typeof value === "string" ? { Literal: { text: value } } : { Choice: { option: value } };
    } else if (changes?.includes(field)) {
      input[field] = { value };
    } else if (field === "items") {
      input.items = value.map(item => Object.fromEntries(Object.entries(item).map(([key, field]) => [camel(key), field])));
    } else {
      input[field] = value;
    }
  }
  return In.jsonCodec().decode(api.BaboonCodecContext.Default, input);
}

function view(value, field) {
  if (typeof value === "bigint") {
    const number = Number(value);
    if (!Number.isSafeInteger(number)) throw new RangeError("Integer outside the portal's safe range");
    return number;
  }
  if (Array.isArray(value)) return value.map(item => view(item, field));
  if (value === undefined || value === null) return null;
  if (typeof value !== "object") return value;
  const row = {};
  const fields = typeof value.toJSON === "function" ? value.toJSON() : value;
  const changes = field === "patch" ? TEXT_CHANGES.taskUpdate.split(" ") : null;
  for (const [key, item] of Object.entries(fields)) {
    if ((field === "patch" || field === "payload") && item === undefined) continue;
    const name = key.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
    if (key === "payload") Object.assign(row, view(item, key));
    else if (changes?.includes(key)) {
      row[name] = item.value ?? null;
    } else row[name] = view(item, key);
  }
  return row;
}

function result(output) {
  const row = view(output, "");
  if (row.flow && (row.task || row.receipt)) return row;
  if (row.mapping) return { ...row.task, mapping: row.mapping };
  if (row.artifact && Object.hasOwn(row, "next_cursor")) return { ...row.artifact, next_cursor: row.next_cursor };
  for (const key of ["task", "upload", "artifact", "flow", "receipt"]) {
    if (row[key] && typeof row[key] === "object") return row[key];
  }
  return row;
}

/** @returns {Api} */
export function createApi(fetch) {
  let writesBlocked = false;
  const unreachable = (status) => new ApiError({
    code: DAEMON_UNREACHABLE,
    message: DAEMON_UNREACHABLE_MESSAGE,
    fix: DAEMON_UNREACHABLE_FIX,
    detail: null,
  }, status);
  /** An error reply without a JSON envelope, built from its HTTP status. */
  function statusError(response) {
    if (response.status === SERVICE_UNAVAILABLE) return unreachable(response.status);
    return new ApiError({
      code: INTERNAL,
      message: "Ori answered HTTP " + response.status + " without error details.",
      fix: null,
      detail: null,
    }, response.status);
  }
  function refusal(response, text) {
    let failure;
    try {
      failure = api.decodeFailure(text);
    } catch {
      return statusError(response);
    }
    return new ApiError(view(failure, ""), response.status);
  }
  async function request(service, method, body) {
    let response;
    let text;
    try {
      response = await fetch("/api/" + service + "/" + method, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        signal: AbortSignal.timeout(TIMEOUT_MS),
        body,
      });
      text = await response.text();
    } catch (cause) {
      if (!(cause instanceof TypeError) && cause.name !== "TimeoutError") throw cause;
      throw unreachable(NO_RESPONSE_STATUS);
    }
    if (response.ok) return text;
    throw refusal(response, text);
  }
  async function exportTasks(request, signal, onDownload) {
    const { format, items } = request;
    if (!Object.hasOwn(EXPORT_NAMES, format)) throw new RangeError("Unknown export format");
    if (items.some(item => !Number.isSafeInteger(item.if_revision) || item.if_revision < 1)) {
      throw new RangeError("Invalid export revision");
    }
    const body = JSON.stringify(request);
    let response;
    try {
      response = await fetch(EXPORT, { method: "POST", headers: { "Content-Type": "application/json" }, body, signal });
      if (!response.ok) throw refusal(response, await response.text());
    } catch (cause) {
      if (cause instanceof TypeError) throw unreachable(NO_RESPONSE_STATUS);
      throw cause;
    }
    signal.throwIfAborted();
    const incomplete = () => new ApiError({
      code: INTERNAL,
      message: "Ori returned an incomplete or unexpected export.",
      fix: "Retry the export. If it fails again, check the daemon connection.",
      detail: null,
    }, response.status);
    const expected = format === "summary" ? "text/markdown" : "application/zip";
    const media = (response.headers.get("Content-Type") ?? "").split(";")[0].trim().toLowerCase();
    const raw = response.headers.get("Content-Length");
    const length = Number(raw);
    if (response.status !== COMPLETE || media !== expected || !/^\d+$/.test(raw) || !Number.isSafeInteger(length) || length < 1) {
      if (response.body) await response.body.cancel();
      throw incomplete();
    }
    const filename = EXPORT_NAMES[format];
    const disposition = response.headers.get("Content-Disposition");
    const match = disposition && /^attachment;\s*filename="([^"]+)"$/i.exec(disposition);
    onDownload(length, match && match[1] === filename ? match[1] : filename);
    const blob = await response.blob().catch(cause => {
      if (cause instanceof TypeError) throw unreachable(NO_RESPONSE_STATUS);
      throw cause;
    });
    signal.throwIfAborted();
    if (blob.size !== length) throw incomplete();
    return blob;
  }
  async function call(name, args) {
    if (writesBlocked && WRITE_TOOLS.includes(name)) {
      throw unreachable(NO_RESPONSE_STATUS);
    }
    const method = camel(name);
    const key = method.toLowerCase();
    const [domain, service] = Object.entries(api).find(([, ns]) => ns.methods?.[key]);
    const { In } = service.methods[key];
    const client = new service[domain + "Client"](async () => { throw new Error("The portal requests JSON"); }, request);
    try {
      return result(await client[method + "Json"](requestBody(method, args, In)));
    } catch (error) {
      if (args.all === true && WORKSPACE_READS.includes(name) && error instanceof ApiError &&
          error.code === CONFLICT && error.status === CONFLICT_STATUS && error.detail == null) {
        error.workspaceConflict = true;
      }
      throw error;
    }
  }
  return {
    isError(value, code) {
      return value instanceof ApiError && (code === null || value.code === code);
    },
    isUnreachable(value) {
      return value instanceof ApiError && value.code === DAEMON_UNREACHABLE;
    },
    isNotFound(value) {
      return value instanceof ApiError && value.code === NOT_FOUND;
    },
    notFound(message) {
      return new ApiError({ code: NOT_FOUND, message, fix: null, detail: null }, NOT_FOUND_STATUS);
    },
    call, exportTasks,
    blockWrites(blocked) {
      writesBlocked = blocked;
    },
    async preview(url, size) {
      const truncated = size > PREVIEW_BYTES;
      const response = await fetch(url, truncated ? { headers: { Range: "bytes=0-" + (PREVIEW_BYTES - 1) } } : {});
      if (response.status !== (truncated ? 206 : 200)) throw new Error("Preview unavailable");
      return { bytes: await response.arrayBuffer(), truncated };
    },
    downloadUrl(scope, name, revision) {
      const query = new URLSearchParams({ project: scope.project, name, revision: String(revision) });
      if (scope.task !== null) query.set("task", scope.task);
      return DOWNLOAD + "?" + query;
    },
    settings() {
      return call("settings", {});
    },
  };
}
