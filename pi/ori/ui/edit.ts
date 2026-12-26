import { createHash, randomUUID } from "node:crypto";
import { constants, existsSync } from "node:fs";
import { chmod, copyFile, link, open, realpath, rename, rm, stat } from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import {
  Answer_Choice,
  Answer_Literal,
  Author,
  input,
  DecisionService,
  ProjectService,
  ArtifactService,
  type Artifact,
  TaskService,
  TextChange,
  type Clients,
  type TaskDetail,
  type TaskLink,
  type TaskReceipt,
} from "ori-api";
import {
  ARCHIVE_DISPOSITIONS, CLOSE_DISPOSITIONS, FINDING_SEVERITIES, KIND_LABELS, capitalised, LINK_TYPES, STATUS_LABELS, yesNoLabel, linkLabel, linkPeer, editable, formatTagList, parseTags,
} from "./vocabulary.js";

export type Action = "New task" | "New child" | "New decision" | "Edit task" | "Change status"
  | "Add note" | "Write answer" | "Reopen" | "Archive branch" | "Restore branch" | "Link to another task"
  | "Remove a link…" | "Append root log" | "Register project" | "Move task" | "Save copy";

export interface Choice {
  value: string;
  label: string;
}

export type EditKey = "title" | "desc" | "next" | "assignee" | "tags" | "acceptance" | "severity" | "evidence" | "blocking"
  | "prUrl" | "position" | "workingRevision";

export interface Field {
  label: string;
  value: string;
  key?: EditKey;
  choices?: readonly Choice[];
  // A multiple field holds the chosen values joined by VALUE_SEPARATOR; cursor marks the choice Space toggles.
  multiple?: boolean;
  cursor?: number;
  // Called with the new text of a text field, so it can update other fields.
  derive?: (text: string, fields: Field[]) => void;
  // A line shown under a choice field, computed from the current values.
  note?: (fields: Field[]) => string;
}

interface EditArguments {
  title?: string;
  desc?: string;
  next?: TextChange;
  assignee?: TextChange;
  tags?: string[];
  acceptance?: string;
  severity?: string;
  evidence?: string;
  blocking?: boolean;
  prUrl?: TextChange;
  position?: TextChange;
  workingRevision?: string;
}

interface EditSpec {
  key: EditKey;
  label: string;
  finding?: boolean;
  emptyAllowed?: boolean;
  choices?: readonly Choice[];
  argument(value: string): EditArguments;
}

const change = (value: string) => new TextChange(value || undefined);

// Order and labels follow the TUI edit form, with Title and Description first.
const EDIT_SPECS: readonly EditSpec[] = [
  { key: "title", label: "Title", argument: title => ({ title }) },
  { key: "desc", label: "Description", emptyAllowed: true, argument: desc => ({ desc }) },
  { key: "next", label: "Next step", emptyAllowed: true, argument: value => ({ next: change(value) }) },
  { key: "assignee", label: "Assignee", emptyAllowed: true, argument: value => ({ assignee: change(value) }) },
  { key: "tags", label: "Tags", emptyAllowed: true, argument: value => ({ tags: parseTags(value) }) },
  { key: "acceptance", label: "Acceptance", emptyAllowed: true, argument: acceptance => ({ acceptance }) },
  { key: "severity", label: "Severity", finding: true, choices: choices(FINDING_SEVERITIES, capitalised),
    argument: severity => ({ severity }) },
  { key: "evidence", label: "Evidence", finding: true, argument: evidence => ({ evidence }) },
  { key: "blocking", label: "Blocking", finding: true, choices: choices(["true", "false"], value => yesNoLabel(value === "true")),
    argument: value => ({ blocking: value === "true" }) },
  { key: "prUrl", label: "PR URL", emptyAllowed: true, argument: value => ({ prUrl: change(value) }) },
  { key: "position", label: "Position", emptyAllowed: true, argument: value => ({ position: change(value) }) },
  { key: "workingRevision", label: "Working revision", emptyAllowed: true, argument: workingRevision => ({ workingRevision }) },
];

// What the editor holds for a stored value: without control characters, so the terminal never receives them.
// A field counts as edited only when its text differs from this, so an untouched field keeps its stored text.
function recordValue(task: TaskDetail, key: EditKey): string {
  const value = task[key];
  if (value === undefined) return "";
  return editable(Array.isArray(value) ? value.join(", ") : String(value));
}

function isFinding(task: TaskDetail): boolean {
  return task.type_ === "defect" || task.type_ === "backlog_item" || task.findingStatus !== undefined || task.findingKind !== undefined;
}

export interface Receipt {
  id: string;
  revision: bigint | undefined;
  // The project whose tab opens once the write succeeds.
  opens?: string;
}

function receipt({ task }: { task: TaskReceipt }): Receipt {
  return { id: task.id, revision: task.revision };
}

export function choices(values: Iterable<string>, label: (value: string) => string): Choice[] {
  return [...values].map(value => ({ value, label: label(value) }));
}

export const VALUE_SEPARATOR = ",";

export function chosenValues(field: Field): string[] {
  return field.value ? field.value.split(VALUE_SEPARATOR) : [];
}

export function chosenLabels(field: Field): string {
  const chosen = chosenValues(field);
  return chosen.length ? field.choices!.filter(choice => chosen.includes(choice.value)).map(choice => choice.label).join(", ") : "Any";
}

export function choiceLabel(field: Field): string {
  return field.choices?.find(choice => choice.value === field.value)?.label ?? field.value;
}

export interface FieldSet {
  action: string;
  fields: Field[];
  dirty: boolean;
}

export interface Draft extends FieldSet {
  action: Action;
  editedOption?: number;
  project: string;
  task?: TaskDetail;
  artifact?: Artifact;
  links: readonly TaskLink[];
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

export interface WorkbenchSession {
  detailsVisible: boolean;
  projects: string[];
  drafts: Map<string, Draft>;
  uncertain?: Submission;
}

export function createWorkbenchSession(): WorkbenchSession {
  return { detailsVisible: true, projects: [], drafts: new Map() };
}

export function draftKey(draft: Draft): string {
  return JSON.stringify([draft.project, draft.task?.id, draft.artifact?.name, draft.action, draft.editedOption, draft.task?.revision.toString()]);
}

export function canEdit(task: TaskDetail): boolean {
  return !task.archived && !task.ancestorHistorical && (task.type_ === "decision" || !task.historical);
}

export function accepts(action: Action, task: TaskDetail): boolean {
  return action === "Restore branch" ? task.archived && task.parent === undefined : canEdit(task);
}

export function startDraft(action: Action, project: string, task: TaskDetail | undefined, links: readonly TaskLink[]): Draft {
  const reason = { label: "Reason (optional)", value: "" };
  const title = { label: "Title", value: "" };
  const desc = { label: "Description", value: "" };
  const tags: Field = { key: "tags", label: "Tags · comma-separated, optional", value: "" };
  const fields: Field[] = [];
  switch (action) {
    case "New task":
    case "New child":
      fields.push(title, desc,
        { label: "Type", value: action === "New child" ? "sub_task" : "task",
          choices: choices(Object.keys(KIND_LABELS).filter(kind => kind !== "decision"), kind => KIND_LABELS[kind]) },
        { label: "Status", value: "planned", choices: choices(Object.keys(STATUS_LABELS), key => STATUS_LABELS[key]) }, tags);
      break;
    case "New decision":
      fields.push({ label: "Question", value: "" }, { label: "Options · one per line, blank for free text", value: "" }, desc, tags);
      break;
    case "Edit task":
      for (const spec of EDIT_SPECS) {
        if (spec.finding && !isFinding(task!)) continue;
        fields.push({ label: spec.label, key: spec.key, value: recordValue(task!, spec.key), choices: spec.choices });
      }
      break;
    case "Change status":
      fields.push({ label: "Status", value: task!.status, choices: choices(Object.keys(STATUS_LABELS), key => STATUS_LABELS[key]) },
        reason, { label: "Close as", value: "completed", choices: choices(CLOSE_DISPOSITIONS, capitalised) });
      break;
    case "Add note":
      fields.push({ label: "Note", value: "" });
      break;
    case "Write answer":
      fields.push({ label: "Written answer", value: "" }, reason);
      break;
    case "Reopen":
    case "Restore branch":
      fields.push(reason);
      break;
    case "Link to another task":
      fields.push({ label: "Relation", value: "0", choices: choices(Array.from(LINK_TYPES.keys(), String), position => LINK_TYPES[Number(position)].label) },
        { label: "Tasks · IDs, comma-separated", value: "" });
      break;
    case "Remove a link…": {
      const labels = links.map(edge => linkLabel(edge, task!.id) + " " + linkPeer(edge, task!.id));
      fields.push({ label: "Link", value: "0", choices: choices(Array.from(labels.keys(), String), position => labels[Number(position)]) });
      break;
    }
    case "Append root log":
      fields.push({ label: "Text", value: "" });
      break;
    case "Archive branch":
      fields.push({ label: "Archived as", value: "completed", choices: choices(ARCHIVE_DISPOSITIONS, capitalised) }, reason);
  }
  return { project, task, action, fields, links, dirty: false };
}

export function registerDraft(path: string): Draft {
  return { project: "", action: "Register project", links: [], dirty: false,
    fields: [{ label: "Path", value: path }, { label: "Key (optional)", value: "" }] };
}

export function saveCopyDraft(file: Artifact, path: string): Draft {
  return { project: file.project, artifact: file, action: "Save copy", links: [], dirty: false, fields: [{ label: "Save to local path", value: path }] };
}

const MODE_MASK = 0o7777;
const COPY_CHUNK_BYTES = 256n << 10n;

const LINK_UNSUPPORTED = ["EPERM", "ENOTSUP", "EXDEV", "ENOSYS"];

// A replacing copy keeps the mode of the file it replaces; a new one is created exclusively.
export async function publishCopy(partial: string, destination: string, replace: boolean, linkFile: typeof link) {
  if (replace) {
    await chmod(partial, (await stat(destination)).mode & MODE_MASK);
    await rename(partial, destination);
    return;
  }
  try {
    await linkFile(partial, destination);
  } catch (error) {
    if (!LINK_UNSUPPORTED.includes((error as NodeJS.ErrnoException).code ?? "")) throw error;
    await copyFile(partial, destination, constants.COPYFILE_EXCL);
  }
}

async function copyStored(client: Clients, file: Artifact, path: string, replace: boolean): Promise<Receipt> {
  const destination = replace ? await realpath(path) : path;
  const partial = join(dirname(destination), "." + basename(destination) + "." + randomUUID() + ".partial");
  try {
    const handle = await open(partial, "wx");
    try {
      const digest = createHash("sha256");
      for (let offset = 0n;;) {
        const part = await client.artifacts.artifactReadJson(input(ArtifactService.methods.artifactread.In,
          { project: file.project, name: file.name, task: file.taskId, revision: file.revision, offset, length: COPY_CHUNK_BYTES }));
        const bytes = Buffer.from(part.bytesBase64, "base64");
        digest.update(bytes);
        await handle.write(bytes);
        if (part.eof) break;
        offset = part.nextOffset;
      }
      if (file.sha256 && digest.digest("hex") !== file.sha256.replace(/^sha256:/, "")) throw new Error("Saved copy does not match the stored checksum");
    } finally {
      await handle.close();
    }
    await publishCopy(partial, destination, replace, link);
  } catch (error) {
    if (error instanceof Error) error.message = error.message.replaceAll(partial, path);
    throw error;
  } finally {
    await rm(partial, { force: true });
  }
  return { id: path, revision: undefined };
}

export const TOP_LEVEL = "(top level)";

const MAX_PARENT_CHOICES = 50;

// The parent field lists the targets matching the filter text.
export function moveDraft(project: string, task: TaskDetail, parents: readonly Choice[]): Draft {
  const matching = (text: string) => {
    const needle = text.trim().toLowerCase();
    const found = parents.filter(parent => !needle || parent.label.toLowerCase().includes(needle));
    return found.length ? found.slice(0, MAX_PARENT_CHOICES) : [{ value: "", label: "No task matches" }];
  };
  const initial = matching("");
  return { project, task, action: "Move task", links: [], dirty: false, fields: [
    { label: "Find a parent", value: "", derive: (text, fields) => {
      const choices = matching(text);
      fields[1].choices = choices;
      if (!choices.some(choice => choice.value === fields[1].value)) fields[1].value = choices[0].value;
    } },
    { label: "New parent", value: initial[0].value, choices: initial },
  ] };
}

export function activeFields(draft: FieldSet) {
  return draft.action === "Change status" && draft.fields[0].value !== "closed"
    ? draft.fields.slice(0, 2) : draft.fields;
}

export function stageChoice(task: TaskDetail, index: number, label: string): Submission {
  const { project, id, revision } = task;
  const request = input(DecisionService.methods.taskanswer.In, {
    project, task: id, ifRevision: revision, requestKey: randomUUID(),
    author: new Author("owner", undefined, undefined), answer: new Answer_Choice(BigInt(index + 1)),
  });
  return { project, id, review: ["Answer " + id, "Option " + (index + 1) + "  " + label],
    send: client => client.decisions.taskAnswerJson(request).then(receipt) };
}

// What every review of a draft reads: the field values in order, the arguments all requests share and the part of the submission all reviews share.
interface Reviewing {
  draft: Draft;
  action: Action;
  project: string;
  fields: Field[];
  values: string[];
  base: { project: string; author: Author; requestKey: string };
  result: { project: string; id: string | undefined; draft: Draft; review: string[] };
}

type TaskAction = Exclude<Action, "Save copy" | "Register project" | "New task" | "New child" | "New decision">;
type Guarded = Reviewing["base"] & { task: string; ifRevision: bigint };

function reviewSaveCopy({ draft, action, project, values: [first] }: Reviewing): Submission {
  const path = resolve(first.trim());
  const file = draft.artifact!;
  const replace = existsSync(path);
  return { project, id: path, draft, review: [action, "File  " + file.name, "To  " + path, ...(replace ? ["Replaces the existing file at this path"] : [])],
    local: true, send: client => copyStored(client, file, path, replace) };
}

function reviewRegistration({ draft, action, values: [first, second] }: Reviewing): Submission {
  const path = first.trim();
  const key = second.trim() || undefined;
  const request = input(ProjectService.methods.projectadd.In, { key, project: path });
  return { project: path, id: path, draft, review: [action, "Path  " + path, ...(key ? ["Key  " + key] : [])],
    send: client => client.projects.projectAddJson(request).then(added => ({ id: added.project, revision: undefined, opens: added.project })) };
}

function reviewCreation({ draft, action, base, result, values: [first, second, third, fourth, fifth] }: Reviewing): Submission {
  const question = action === "New decision";
  const options = question && second.trim() ? second.split("\n").map(line => line.trim()) : undefined;
  if (options?.some(option => !option)) throw new Error("Each option needs text");
  const tags = parseTags(question ? fourth : fifth);
  if (tags.length) result.review.push("Tags: " + formatTagList(tags));
  const request = input(TaskService.methods.taskadd.In, { ...base, title: first, desc: question ? third : second, tags: tags.length ? tags : undefined,
    type: question ? "decision" : third, status: question ? undefined : fourth, parent: draft.task?.id, options });
  return { ...result, send: client => client.tasks.taskAddJson(request).then(receipt) };
}

function reviewLink({ base, result, values: [first, second] }: Reviewing, task: TaskDetail, guarded: Guarded): Submission {
  const ids = second.split(",").map(id => id.trim()).filter(Boolean);
  if (!ids.length) throw new Error("Enter at least one task ID");
  const type = LINK_TYPES[Number(first)];
  const unchanged: Receipt = { id: task.id, revision: undefined };
  if (type.incoming) {
    if (ids.length !== 1) throw new Error("Enter one source task ID for this relation");
    // The owner is the typed task, whose revision Pi has not read.
    const request = input(TaskService.methods.tasklink.In, { ...base, task: ids[0], targets: [task.id], relation: type.relation });
    return { ...result, send: client => client.tasks.taskLinkJson(request).then(() => unchanged) };
  }
  const request = input(TaskService.methods.tasklink.In, { ...guarded, targets: ids, relation: type.relation });
  return { ...result, send: client => client.tasks.taskLinkJson(request).then(() => unchanged) };
}

function reviewUnlink({ draft, base, result, values: [first] }: Reviewing, task: TaskDetail): Submission {
  const edge = draft.links[Number(first)];
  // Reading the source revision inside send() would change the retried arguments; the receipt check refuses a reused key with different arguments.
  const request = input(TaskService.methods.taskunlink.In, { ...base, task: edge.source, targets: [edge.target], relation: edge.relation,
    ifRevision: edge.source === task.id ? task.revision : undefined });
  return { ...result, send: client => client.tasks.taskUnlinkJson(request).then(() => ({ id: task.id, revision: undefined })) };
}

function reviewEdit({ fields, result }: Reviewing, task: TaskDetail, guarded: Guarded): Submission {
  const update: EditArguments = {};
  for (const field of fields) {
    const stored = recordValue(task, field.key!);
    if (field.value === stored) continue;
    const spec = EDIT_SPECS.find(item => item.key === field.key)!;
    if (!field.value && !spec.emptyAllowed) throw new Error(field.label + " cannot be empty");
    const argument = spec.argument(field.value);
    if (argument.tags) {
      if (argument.tags.join(", ") === stored) continue;
      result.review.push("Tags: " + (formatTagList(argument.tags) || "(cleared)"));
    } else result.review.push(reviewField(field));
    Object.assign(update, argument);
  }
  if (!Object.keys(update).length) throw new Error("No edits to review");
  return { ...result, send: client => client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In, { ...guarded, ...update })).then(receipt) };
}

function reviewOnTask(reviewing: Reviewing, task: TaskDetail, action: TaskAction): Submission {
  const { base, result, fields, values: [first, second, third] } = reviewing;
  const guarded = { ...base, task: task.id, ifRevision: task.revision };
  switch (action) {
    case "Add note":
      return { ...result, send: client => client.tasks.taskNoteJson(input(TaskService.methods.tasknote.In, { ...guarded, text: first })).then(receipt) };
    case "Reopen":
    case "Restore branch":
      return { ...result, send: client => client.tasks.taskReopenJson(input(TaskService.methods.taskreopen.In,
        { ...guarded, reason: first.trim() ? first : undefined })).then(receipt) };
    case "Archive branch":
      return { ...result, send: client => client.tasks.taskArchiveJson(input(TaskService.methods.taskarchive.In,
        { ...guarded, archiveDisposition: first, reason: second.trim() ? second : undefined })).then(receipt) };
    case "Link to another task":
      return reviewLink(reviewing, task, guarded);
    case "Remove a link…":
      return reviewUnlink(reviewing, task);
    case "Append root log":
      return { ...result, send: client => client.tasks.taskLogJson(input(TaskService.methods.tasklog.In, { ...guarded, text: first }))
        .then(out => ({ id: out.taskId, revision: out.revision })) };
    case "Move task": {
      const toTop = second === TOP_LEVEL;
      return { ...result, review: [action, task.id, "New parent  " + choiceLabel(fields[1])], send: client => client.tasks.taskMoveJson(input(TaskService.methods.taskmove.In,
        { ...guarded, parent: toTop ? undefined : second, root: toTop ? true : undefined })).then(receipt) };
    }
    case "Write answer":
      return { ...result, send: client => client.decisions.taskAnswerJson(input(DecisionService.methods.taskanswer.In,
        { ...guarded, answer: new Answer_Literal(first), reason: second || undefined })).then(receipt) };
    case "Edit task":
      return reviewEdit(reviewing, task, guarded);
    case "Change status":
      if (first === task.status) throw new Error("Choose a different status");
      return { ...result, send: client => client.tasks.taskUpdateJson(input(TaskService.methods.taskupdate.In,
        { ...guarded, status: first, reason: second.trim() ? second : undefined, disposition: third })).then(receipt) };
  }
}

const reviewField = (field: Field) => field.label + "  " + (choiceLabel(field) || "—");

export function review(draft: Draft): Submission {
  const { project, task, action } = draft;
  const fields = activeFields(draft);
  const values = fields.map(field => field.value);
  if (action !== "Reopen" && action !== "Restore branch" && action !== "Move task" && !values[0].trim()) throw new Error(fields[0].label + " is required");
  const summary = action === "Remove a link…" ? [action, "Remove link  " + values[0]]
    : action === "Edit task" ? [action] : [action, ...fields.filter(field => field.key !== "tags").map(reviewField)];
  const base = { project, author: new Author("owner", undefined, undefined), requestKey: randomUUID() };
  const reviewing: Reviewing = { draft, action, project, fields, values, base, result: { project, id: task?.id, draft, review: summary } };
  if (action === "Save copy") return reviewSaveCopy(reviewing);
  if (action === "Register project") return reviewRegistration(reviewing);
  if (action === "New task" || action === "New child" || action === "New decision") return reviewCreation(reviewing);
  if (action === "Move task" && !values[1]) throw new Error("No task matches the filter");
  if (!task) throw new Error("Missing task for " + action);
  return reviewOnTask(reviewing, task, action);
}

export function previousDraft(session: WorkbenchSession, draft: Draft) {
  const same = session.drafts.get(draftKey(draft));
  if (same) return same;
  return [...session.drafts.values()].reverse().find(old =>
    old.editedOption === draft.editedOption && old.project === draft.project &&
    old.action === draft.action && old.task?.id === draft.task?.id);
}

export function adoptRevision(session: WorkbenchSession, draft: Draft, latest: TaskDetail) {
  const previous = draft.task;
  if (!previous || previous.project !== latest.project || previous.id !== latest.id) throw new Error("Different task");
  session.drafts.delete(draftKey(draft));
  if (draft.action === "Edit task") {
    for (const field of draft.fields) {
      let value = field.value;
      if (field.key === "tags") {
        try {
          value = parseTags(value).join(", ");
        } catch {
          // Keep invalid input for the user to correct before review.
          continue;
        }
      }
      if (value === recordValue(previous, field.key!)) field.value = recordValue(latest, field.key!);
    }
  }
  draft.task = latest;
  session.drafts.set(draftKey(draft), draft);
}
