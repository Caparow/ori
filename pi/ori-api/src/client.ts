import {
  ActivityService,
  ArtifactService,
  DecisionService,
  FlowService,
  ProjectService,
  SearchService,
  StatusService,
  TaskService,
  decodeFailure,
  type Failure,
} from "../contract/index.js";
import { lstatSync, realpathSync } from "node:fs";
import { dirname, join } from "node:path";

export const READ_RETRY_MS = [500, 1000, 2000, 5000] as const;
const DEFAULT_PORT = 7319;
const REQUEST_TIMEOUT_MS = 15_000;

class HttpError extends Error {
  constructor(readonly status: number) {
    super("Ori HTTP " + status + ". Check the daemon and extension revisions.");
  }
}

export function transient(error: unknown): boolean {
  if (error instanceof HttpError || error instanceof Refusal) return error.status >= 500 || error.status === 429;
  return (
    (error instanceof TypeError && error.cause !== undefined) ||
    (error instanceof DOMException && error.name === "TimeoutError")
  );
}

export class Refusal extends Error {
  constructor(
    readonly failure: Failure,
    readonly status: number,
  ) {
    super(failure.message);
  }
}

export type ContainingProject = { project: string } | { unregistered: string };

const LEDGER_MARKER = join(".ori", "ledger.db");

// The server's rule (containing_project): the nearest ancestor that is registered or holds a ledger decides.
export function suggestedProject(cwd: string, projects: readonly string[]): ContainingProject | undefined {
  for (let dir = realpathSync(cwd); ; dir = dirname(dir)) {
    if (projects.includes(dir)) return { project: dir };
    try {
      lstatSync(join(dir, LEDGER_MARKER));
      return { unregistered: dir };
    } catch (error) {
      const code = (error as NodeJS.ErrnoException).code;
      if (code !== "ENOENT" && code !== "ENOTDIR") throw error;
    }
    if (dirname(dir) === dir) return undefined;
  }
}

export interface Clients {
  status: StatusService.StatusServiceClient;
  projects: ProjectService.ProjectServiceClient;
  activity: ActivityService.ActivityServiceClient;
  tasks: TaskService.TaskServiceClient;
  decisions: DecisionService.DecisionServiceClient;
  search: SearchService.SearchServiceClient;
  artifacts: ArtifactService.ArtifactServiceClient;
  flows: FlowService.FlowServiceClient;
}

export class Daemon {
  private readonly origin: string;
  constructor(
    port: string | undefined,
    private readonly request: typeof fetch,
  ) {
    const value = port === undefined ? DEFAULT_PORT : Number(port);
    if (!Number.isInteger(value) || value < 1 || value > 65535) throw new Error("Invalid ORI_PORT");
    this.origin = "http://127.0.0.1:" + value;
  }

  client(signal: AbortSignal): Clients {
    const post = async (service: string, method: string, body: string | Uint8Array) => {
      const type = typeof body === "string" ? "application/json" : "application/octet-stream";
      const response = await this.request(this.origin + "/api/" + service + "/" + method, {
        method: "POST",
        headers: { "Content-Type": type },
        body: typeof body === "string" ? body : body.slice(),
        redirect: "error",
        signal: AbortSignal.any([signal, AbortSignal.timeout(REQUEST_TIMEOUT_MS)]),
      });
      const received = response.headers.get("content-type");
      if (!response.ok) {
        const message = await response.text();
        if (received === "application/json") throw new Refusal(decodeFailure(message), response.status);
        throw new HttpError(response.status);
      }
      if (received !== type) throw new Error("Unexpected Ori response format");
      return response;
    };
    const ueba = async (service: string, method: string, body: Uint8Array) =>
      new Uint8Array(await (await post(service, method, body)).arrayBuffer());
    const json = async (service: string, method: string, body: string) => (await post(service, method, body)).text();
    return {
      status: new StatusService.StatusServiceClient(ueba, json),
      projects: new ProjectService.ProjectServiceClient(ueba, json),
      activity: new ActivityService.ActivityServiceClient(ueba, json),
      tasks: new TaskService.TaskServiceClient(ueba, json),
      decisions: new DecisionService.DecisionServiceClient(ueba, json),
      search: new SearchService.SearchServiceClient(ueba, json),
      artifacts: new ArtifactService.ArtifactServiceClient(ueba, json),
      flows: new FlowService.FlowServiceClient(ueba, json),
    };
  }

  async events(path: string, signal: AbortSignal): Promise<ReadableStream<Uint8Array>> {
    const url = new URL(path, this.origin);
    if (!path.startsWith("/") || url.origin !== this.origin) throw new Error("Invalid Ori event URL");
    const response = await this.request(url, { signal, redirect: "error" });
    if (!response.ok || !response.body || !response.headers.get("content-type")?.startsWith("text/event-stream")) {
      throw new Error("Expected an Ori event stream");
    }
    return response.body;
  }
}
