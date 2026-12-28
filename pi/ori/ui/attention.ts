import { input, ProjectService, type Clients, type Failure, type ProjectSummary } from "ori-api";
import { UNREADABLE_TAB, type UnreadableSource, ALL_PROJECTS_KEY } from "./page.js";

export async function workspaceAttention(client: Clients, project?: string) {
  const scope = project ? { project } : { all: true };
  const status = await client.projects.projectStatusJson(input(ProjectService.methods.projectstatus.In, scope));
  const count = status.counts.attention;
  const unavailable = BigInt(status.projects.filter(isUnreadable).length);
  return { status, count, unavailable, project };
}

type Attention = Awaited<ReturnType<typeof workspaceAttention>>;

export function isUnreadable(summary: ProjectSummary): summary is ProjectSummary & { error: Failure } {
  return !!summary.error;
}

export function sourceOf(error: Failure): UnreadableSource {
  return { cause: error.cause ?? error.message, fix: error.fix };
}

export function unreadableProjects(attention: Attention): Set<string> {
  const unreadable = new Set<string>();
  for (const summary of attention.status.projects) if (isUnreadable(summary)) unreadable.add(summary.project);
  return unreadable;
}

export interface TabCounts {
  attention: Record<string, string>;
  decisions: Record<string, string>;
}

// S21: a project's count is its open decisions, blocked tasks and waiting flows; zero shows nothing.
export function tabCounts(attention: Attention, unreadable = unreadableProjects(attention)): TabCounts {
  const result: TabCounts = { attention: {}, decisions: {} };
  function put(key: string, marks: Record<string, string>, value: bigint | undefined) {
    if (value === undefined) throw new Error("Status without a tab count: " + (key || "all projects"));
    if (value > 0n) marks[key] = "(" + value + ")";
  }
  function count(key: string, counts: { attention?: bigint; openDecisions?: bigint }) {
    put(key, result.attention, counts.attention);
    put(key, result.decisions, counts.openDecisions);
  }
  if (attention.project === undefined) count(ALL_PROJECTS_KEY, attention.status.counts);
  for (const summary of attention.status.projects) if (!unreadable.has(summary.project)) count(summary.project, summary);
  for (const project of unreadable) result.attention[project] = UNREADABLE_TAB;
  return result;
}

export { UNREADABLE_TAB } from "./page.js";
