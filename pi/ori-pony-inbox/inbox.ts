import { readFileSync, realpathSync } from "node:fs";
import { basename, dirname, isAbsolute, join } from "node:path";
import type { ExtensionAPI, ExtensionContext } from "@earendil-works/pi-coding-agent";

const PACKAGE = "ponygirls-inbox";
const CHANNEL = "ponygirls-inbox:questions:v1";

export interface AskInput {
  question: string;
  context: string;
  options: string[];
  recommended: number[];
  recommendation: string;
  sessionId: string;
  toolCallId: string;
}

export type Activity = { revision: number; at: string } & (
  | { kind: "comment" | "block"; comment: string }
  | { kind: "unblock" }
);

export interface Question extends AskInput {
  kind: "question";
  id: string;
  project: string;
  number: number;
  revision: number;
  createdAt: string;
  updatedAt: string;
  activity: readonly Activity[];
  status: "pending" | "blocked" | "answered" | "dismissed";
  answer: string | null;
}

export interface Questions {
  readonly project: string;
  readonly storageKey: string;
  list(): Question[];
  get(id: string): Question;
  ask(input: AskInput): Question;
  askIfUnchanged?(input: AskInput, guard: { id: string; revision: number }): Question;
  resolve(id: string, revision: number, resolution:
    | { status: "answered"; answer: string }
    | { status: "dismissed"; note: string | null }): Question;
  generation(): string;
}

export interface Inbox {
  projectFor(directory: string): string;
  questions(): Questions;
}

export function loadInbox(pi: ExtensionAPI, ctx: ExtensionContext): Inbox {
  const source = pi.getCommands().find(command => command.name === "inbox" && command.source === "extension")?.sourceInfo;
  if (!source || (source.scope !== "user" && source.scope !== "temporary") || !isAbsolute(source.path))
    throw new Error("Load the ponygirls-inbox extension from a user or explicit Pi extension path");
  const entry = realpathSync(source.path);
  const root = dirname(entry);
  if (basename(entry) !== "index.ts" || basename(root) !== PACKAGE ||
      JSON.parse(readFileSync(join(root, "package.json"), "utf8")).name !== PACKAGE)
    throw new Error("The active /inbox command does not come from ponygirls-inbox/index.ts");
  const responses: Inbox[] = [];
  pi.events.emit(CHANNEL, {
    cwd: ctx.cwd, sessionId: ctx.sessionManager.getSessionId(),
    accept(api: Inbox) { responses.push(api); },
  });
  if (!responses.length) throw new Error("Load a ponygirls-inbox extension supporting " + CHANNEL);
  if (responses.length !== 1) throw new Error("Multiple providers for " + CHANNEL);
  const [api] = responses;
  if (!api || typeof api.projectFor !== "function" || typeof api.questions !== "function")
    throw new Error("Invalid response for " + CHANNEL);
  return api;
}
