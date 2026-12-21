import * as api from "../../api/browser.mjs";

const TIMEOUT_MS = 30000;
const DOWNLOAD = "/admin/api/artifacts/download";
/** The one spelling of the code for a daemon that cannot be reached. */
export const DAEMON_UNREACHABLE = "daemon_unreachable";
const INTERNAL = "internal";
const SERVICE_UNAVAILABLE = 503;
const NOT_FOUND = "not_found";
const NOT_FOUND_STATUS = 404;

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

/**
 * @typedef {{call(name: string, args: object): Promise<object>, isError(value: unknown, code: string|null): boolean,
 *   isUnreachable(value: unknown): boolean, notFound(message: string): ApiError,
 *   downloadUrl(scope: {project: string, task: string|null}, name: string, revision: number): string,
 *   settings(): Promise<{semantic_search: boolean, semantic_fix: string|null}>}} Api
 */

function camel(name) {
  return name.replace(/_(.)/g, (_, c) => c.toUpperCase());
}

function requestBody(method, args, In) {
  const input = {};
  for (const [key, value] of Object.entries(args)) {
    const field = camel(key);
    if (method === "taskAnswer" && field === "answer") {
      input.answer = typeof value === "string" ? { Literal: { text: value } } : { Choice: { option: value } };
    } else if (["next", "deadline"].includes(field) || (["taskAdd", "taskUpdate"].includes(method)
      && ["assignee", "position", "prUrl"].includes(field))) {
      input[field] = { value };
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
  for (const [key, item] of Object.entries(fields)) {
    if ((field === "patch" || field === "payload") && item === undefined) continue;
    const name = key.replace(/[A-Z]/g, c => "_" + c.toLowerCase());
    if (key === "payload") Object.assign(row, view(item, key));
    else if (field === "patch" && ["assignee", "position", "prUrl", "next"].includes(key)) {
      row[name] = item.value ?? null;
    } else row[name] = view(item, key);
  }
  return row;
}

function result(output) {
  const row = view(output, "");
  if (row.mapping) return { ...row.task, mapping: row.mapping };
  for (const key of ["task", "upload", "artifact", "flow", "receipt"]) {
    if (row[key] && typeof row[key] === "object") return row[key];
  }
  return row;
}

/** @returns {Api} */
export function createApi(fetch, location) {
  const unreachable = (status) => new ApiError({
    code: DAEMON_UNREACHABLE,
    message: "Ori is not running on " + location.host + ".",
    fix: "Start it with ori serve.",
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
      throw unreachable(0);
    }
    if (response.ok) return text;
    let failure;
    try {
      failure = api.decodeFailure(text);
    } catch {
      throw statusError(response);
    }
    throw new ApiError(view(failure, ""), response.status);
  }
  async function call(name, args) {
    const method = camel(name);
    const key = method.toLowerCase();
    const [domain, service] = Object.entries(api).find(([, ns]) => ns.methods?.[key]);
    const { In } = service.methods[key];
    const client = new service[domain + "Client"](async () => { throw new Error("The portal requests JSON"); }, request);
    return result(await client[method + "Json"](requestBody(method, args, In)));
  }
  return {
    isError(value, code) {
      return value instanceof ApiError && (code === null || value.code === code);
    },
    isUnreachable(value) {
      return value instanceof ApiError && value.code === DAEMON_UNREACHABLE;
    },
    notFound(message) {
      return new ApiError({ code: NOT_FOUND, message, fix: null, detail: null }, NOT_FOUND_STATUS);
    },
    call,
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
