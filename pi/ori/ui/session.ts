import type { Artifact, Clients, TaskDetail, ListedLink } from "ori-api";
import { type View } from "./route.js";
import type { FieldSet } from "./fields.js";

export type Action = "New task" | "New child" | "New decision" | "Edit task" | "Change status"
  | "Add note" | "Write answer" | "Reopen" | "Archive branch" | "Restore branch" | "Link to another task"
  | "Remove a link…" | "Append root log" | "Register project" | "Move task" | "Save copy";

export interface Receipt {
  id: string;
  revision: bigint | undefined;
  // The project whose tab opens once the write succeeds.
  opens?: string;
}

export interface Draft extends FieldSet {
  action: Action;
  editedOption?: number;
  project: string;
  task?: TaskDetail;
  artifact?: Artifact;
  links: readonly ListedLink[];
}

export interface Submission {
  project: string;
  // The write touches only the local disk, so a failure is never an uncertain delivery.
  local?: boolean;
  id?: string;
  review: string[];
  draft?: Draft;
  send(client: Clients): Promise<Receipt>;
}

// Which branches of a tree are folded, by the key of their row. A branch keeps its entry when the list is read again.
export type Folds = Map<string, boolean>;

export interface FilterDraft {
  values: Map<string, { value: string; cursor?: number }>;
  position: number;
}

export interface WorkbenchSession {
  searchDrafts: Map<string, { text: string; cursor: number }>;
  filterDrafts: Map<string, FilterDraft>;
  lastClosedDraft?: { kind: "search" | "filters"; project: string | undefined; view: View };
  // The tree of a project and that of All Projects fold apart from each other.
  folds: { project: Folds; all: Folds };
  detailsVisible: boolean;
  projects: string[];
  drafts: Map<string, Draft>;
  uncertain?: Submission;
}

export function createWorkbenchSession(): WorkbenchSession {
  return { folds: { project: new Map(), all: new Map() }, detailsVisible: true, projects: [], drafts: new Map(), searchDrafts: new Map(), filterDrafts: new Map() };
}

export function draftKey(draft: Draft): string {
  const { project, action, artifact, task, editedOption } = draft;
  return JSON.stringify(artifact
    ? [project, action, artifact.taskId, artifact.name, artifact.revision.toString()]
    : [project, action, task?.id, editedOption]);
}

export function previousDraft(session: WorkbenchSession, draft: Draft) {
  const same = session.drafts.get(draftKey(draft));
  return draft.artifact && same ? { ...same, artifact: draft.artifact } : same;
}
