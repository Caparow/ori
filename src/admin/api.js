// HTTP client for the daemon's portal routes and its error envelope.

const CALL = "/admin/api/call/";
const DOWNLOAD = "/admin/api/artifacts/download";
const SETTINGS = "/admin/api/settings";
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
  async function request(path, init) {
    let response;
    try {
      response = await fetch(path, init);
    } catch (cause) {
      if (!(cause instanceof TypeError)) throw cause;
      throw unreachable(0);
    }
    if (response.ok) return response.json();
    const text = await response.text();
    let envelope;
    try {
      envelope = JSON.parse(text);
    } catch (cause) {
      if (!(cause instanceof SyntaxError)) throw cause;
      throw statusError(response);
    }
    if (envelope === null || typeof envelope !== "object" || typeof envelope.code !== "string") {
      throw statusError(response);
    }
    throw new ApiError({ code: envelope.code, message: envelope.message, fix: envelope.fix ?? null,
      detail: envelope.detail ?? null }, response.status);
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
    call(name, args) {
      return request(CALL + name, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(args),
      });
    },
    downloadUrl(scope, name, revision) {
      const query = new URLSearchParams({ project: scope.project, name, revision: String(revision) });
      if (scope.task !== null) query.set("task", scope.task);
      return DOWNLOAD + "?" + query;
    },
    settings() {
      return request(SETTINGS, {});
    },
  };
}
