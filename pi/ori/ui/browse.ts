import { basename } from "node:path";
import {
  complete,
  input,
  ActivityService,
  ArtifactService,
  DecisionService,
  FlowService,
  ProjectService,
  SearchService,
  TaskService,
  pages,
  remainder,
  type Artifact,
  type Event,
  type Clients,
  type SearchHit,
  type TaskSummary,
  type UnavailableProject,
} from "ori-api";
import { readTask, type RecordDetail } from "./ledger.js";

export const views = ["Needs you", "Tasks", "Decisions", "Timeline", "Flows", "Search"] as const;
export type View = typeof views[number] | "Files" | "Projects";
export interface Route {
  view: View;
  project?: string;
  fileProject?: string;
  task?: string;
  query: string;
  finished: boolean;
  allDecisions: boolean;
}

type Target = { kind: "task" | "flow" | "project" }
  | { kind: "event"; event: Event }
  | { kind: "hit"; hit: SearchHit }
  | { kind: "file"; file: Artifact };

export interface Row {
  key: string;
  project: string;
  id: string;
  title: string;
  state: string;
  depth: number;
  target: Target;
}

export interface List {
  rows: Row[];
  warnings: string[];
}

export interface Detail {
  lines: string[];
  record?: RecordDetail;
}

function row(project: string, id: string, state: string, title: string, target: Target): Row {
  const identity = target.kind === "event" ? target.event.eventId
    : target.kind === "hit" ? target.hit.hit : target.kind === "file" ? target.file.name : id;
  return { project, id, state, title, target, depth: 0, key: JSON.stringify([project, id, target.kind, identity]) };
}

function taskRow(t: { project: string; id: string; status: string; title: string }) {
  return row(t.project, t.id, t.status, t.title, { kind: "task" });
}

function tree(items: TaskSummary[]) {
  const depths = new Map<string, number>();
  return items.map(item => {
    const result = taskRow(item);
    result.depth = item.parent ? (depths.get(JSON.stringify([item.project, item.parent])) ?? 0) + 1 : 0;
    depths.set(JSON.stringify([item.project, item.id]), result.depth);
    if (item.disposition === "rejected") result.state = "rejected";
    return result;
  });
}

function owningProject(path: string | undefined, scope: string | undefined) {
  const project = path ?? scope;
  if (!project) throw new Error("Missing project in workspace result");
  return project;
}

export async function browse(client: Clients, route: Route): Promise<List> {
  const { view } = route;
  const project = view === "Files" ? route.project ?? route.fileProject : route.project;
  const scope = project ? { project } : { all: true };
  const warnings = new Set<string>();
  const rows: Row[] = [];
  function collect<T>(parts: { items: T[]; unavailable?: UnavailableProject[] }[]): T[] {
    for (const page of parts) {
      for (const item of page.unavailable ?? []) warnings.add(item.project + " · " + item.error.message);
    }
    return parts.flatMap(part => part.items);
  }
  const flows = async (state?: string) => collect(await pages(cursor =>
    client.flows.flowListJson(input(FlowService.methods.flowlist.In, { ...scope, state, cursor })))).map(f =>
      row(owningProject(f.project, project), f.taskId, f.state, f.title, { kind: "flow" }));

  switch (view) {
    case "Projects": {
      const list = await client.projects.projectListJson(input(ProjectService.methods.projectlist.In, {}));
      rows.push(row("", "", "", "All projects", { kind: "project" }));
      for (const path of list.projects) rows.push(row(path, "", "", path, { kind: "project" }));
      break;
    }
    case "Needs you": {
      const [status, waiting, roots] = await Promise.all([
        client.projects.projectStatusJson(input(ProjectService.methods.projectstatus.In, scope)),
        flows("waiting"),
        pages(cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
          { ...scope, root: true, status: "in-progress", excludeDecisions: true, cursor }))),
      ]);
      for (const summary of status.projects) if (summary.error) warnings.add(summary.project + " · " + summary.error.message);
      if (status.more.needsInput || status.more.decisionsOpen || status.more.blocked) {
        warnings.add("Showing attention highlights · see Tasks and Decisions for all rows");
      }
      for (const item of status.decisionsOpen) rows.push(row(item.project, item.id, "open", item.title, { kind: "task" }));
      for (const item of status.needsInput) rows.push(row(item.project, item.id, "needs input", item.title, { kind: "task" }));
      rows.push(...status.blocked.map(taskRow), ...waiting, ...collect(roots).map(taskRow));
      break;
    }
    case "Tasks": {
      const parts = await pages(cursor => client.tasks.taskListJson(input(TaskService.methods.tasklist.In,
        { ...scope, cursor, excludeDecisions: true, view: route.finished ? "all" : "current" })));
      rows.push(...tree(collect(parts)));
      break;
    }
    case "Decisions": {
      const parts = await pages(cursor => client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
        { ...scope, state: route.allDecisions ? undefined : "open", cursor })));
      for (const d of collect(parts)) rows.push(row(d.project, d.id, d.resolution ?? d.status, d.title, { kind: "task" }));
      break;
    }
    case "Timeline": {
      const parts = await pages(cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In, { ...scope, cursor })));
      for (const event of collect(parts)) rows.push(row(owningProject(event.project, project),
        event.taskId ?? "", event.type_, event.taskTitle ?? event.description ?? event.recordedAt ?? "", { kind: "event", event }));
      break;
    }
    case "Flows":
      rows.push(...await flows());
      break;
    case "Search":
      if (route.query) {
        const parts = await pages(cursor => client.search.searchQueryJson(input(SearchService.methods.searchquery.In,
          { ...scope, cursor, text: route.query, verbose: true })));
        for (const part of parts) {
          if (part.partial || part.unavailableCount) warnings.add("Partial search · " + part.unavailableCount + " unavailable");
          for (const hit of part.items) rows.push(row(owningProject(hit.project, project), hit.taskId ?? hit.task ?? "",
            hit.field, hit.text || hit.snippet || hit.label || "", { kind: "hit", hit }));
        }
      }
      break;
    case "Files":
      if (project) {
        const parts = await pages(cursor => client.artifacts.artifactListJson(input(ArtifactService.methods.artifactlist.In,
          { project, task: route.task, direct: true, cursor })));
        for (const file of collect(parts)) rows.push(row(project, file.taskId ?? "", "r" + file.revision, file.name, { kind: "file", file }));
      }
  }
  // Attention groups overlap. Keep the first (most urgent) reason to show each task.
  const unique = new Map<string, Row>();
  for (const item of rows) if (!unique.has(item.key)) unique.set(item.key, item);
  return { rows: [...unique.values()], warnings: [...warnings] };
}

export function projectName(path: string) {
  return path ? basename(path) || path : "All projects";
}

export async function inspect(client: Clients, item: Row): Promise<Detail> {
  const { target, project, id: task } = item;
  const scope = { project, task };
  switch (target.kind) {
    case "task": {
      const record = await readTask(client, project, task);
      const t = record.task;
      const lines = [t.desc ?? ""];
      if (t.parent) lines.unshift("Parent  " + t.parent + "  " + (t.parentTitle ?? ""));
      if (t.type_ === "decision") {
        if (t.answer !== undefined) lines.push("Answer  " + (t.chosenOption ? "#" + t.chosenOption + "  " : "Written  ") + t.answer,
          t.reason ?? "", "By " + (t.answerer?.agent ?? t.answerer?.kind ?? "unknown"));
        if (t.archived || t.ancestorHistorical) lines.unshift("Read only · historical branch");
      } else {
        const children = await pages(cursor => client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
          { ...scope, cursor, direct: true })));
        for (const child of children.flatMap(page => page.items)) {
          lines.push("Decision  " + child.id + "  " + child.resolution + "  " + child.title);
        }
      }
      for (const note of record.notes) lines.push("Note  " + note);
      return { record, lines: lines.filter(Boolean) };
    }
    case "flow": {
      const { flow } = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, scope));
      const lines = ["Flow  " + flow.state];
      if (flow.wait) lines.push("Waiting for  " + flow.wait.key + "  " + (flow.wait.reason ?? ""));
      for (const key of ["checkpoint", "next", "outcome"] as const) {
        const text = await complete(client, project, task, flow.continuations, key, flow[key]);
        if (text) lines.push(key + "  " + text);
      }
      if (flow.budget) lines.push("Budget  " + flow.budget.used + " / " + (flow.budget.cap ?? "unlimited")
        + "  ·  " + flow.budget.open + " open  " + (flow.budget.deadline ?? ""));
      for (const pass of flow.openPasses) lines.push("Pass " + pass.round + "  " + pass.key + "  " + pass.assignment);
      return { lines };
    }
    case "file": {
      const { name, taskId, revision } = target.file;
      const { artifact: file } = await client.artifacts.artifactShowJson(input(ArtifactService.methods.artifactshow.In,
        { project, name, task: taskId, revision, versions: true }));
      const lines: string[] = [];
      const describe = (version: Pick<Artifact, "revision" | "source" | "size" | "sha256">) => {
        lines.push("Revision " + version.revision + "  ·  " + version.source,
          version.size === undefined ? "Size unknown" : version.size + " bytes",
          version.sha256 ? "SHA-256  " + version.sha256 : "No digest");
      };
      describe(file);
      lines.push(file.location);
      for (const version of file.versions ?? []) if (version.revision !== revision) describe(version);
      if (file.more) lines.push("More revisions available in Ori");
      return { lines };
    }
    case "event": {
      const e = target.event;
      const lines = [e.recordedAt, e.author?.agent ?? e.author?.kind, e.description, e.reason, e.newStatus].filter(v => v !== undefined);
      if (e.cursor) lines.push(JSON.stringify(JSON.parse(await remainder(client, project, e.taskId, e.cursor)), null, 2));
      else if (e.payload) lines.push(JSON.stringify(e.payload.toJSON(), (_, v) => typeof v === "bigint" ? String(v) : v, 2));
      return { lines };
    }
    case "hit": {
      const { hit } = target.hit;
      let offset: bigint | undefined = 0n;
      let text = "";
      while (offset !== undefined) {
        const part = await client.search.searchReadJson(input(SearchService.methods.searchread.In, { project, hit, offset }));
        text += part.text;
        offset = part.nextOffset;
      }
      return { lines: [target.hit.text, text] };
    }
    case "project":
      return { lines: [project || "Browse every registered project"] };
  }
}
