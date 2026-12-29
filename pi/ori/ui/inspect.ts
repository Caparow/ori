import { complete, input, ActivityService, ArtifactService, DecisionService, FlowService, SearchService, TaskService, remainder, type Artifact, type Event, type Flow, type Clients } from "ori-api";
import { READER_LIMIT, REVISION_LIMIT, scopedPage, hasMore, readPages, type PageKey, type PageReader, type Paging } from "./paging.js";
import { entryText, readTask } from "./ledger.js";
import { NO_FLOW, chipText, type Chip, STATUS_LABELS, actorLabel, budgetDetail, clockLabel, FIELD_GAP, displayStatus, dateTimeLabel, flowChip, formatTagList, hashLabel, revisionLabel, capitalised, sizeLabel, statusChip, waitDetail, waitLabel, linkIdentity, linkLabel, yesNoLabel } from "./vocabulary.js";
import { fileRows, fileVersions, taskRow, type TaskTab, type FactKey, type UnreadableSource, type Row, type Detail } from "./page.js";
import { eventLabel, eventSentence, eventName } from "./events.js";

const FLOW_TEXTS = ["checkpoint", "next", "outcome"] as const;

export function unavailableDetail(sources: { label: string; source: UnreadableSource }[]): Detail {
  const sections: Detail["sections"] = [];
  sources.forEach(({ label, source }, i) => {
    if (i) sections.push({ label: "", body: "" });
    const cause = source.cause.endsWith(".") ? source.cause : source.cause + ".";
    sections.push({ label: "", body: label + " " + cause }, { label: "", body: source.fix }, { label: "", body: "", retry: "sentence" });
  });
  return { sections };
}

export function inspect(client: Clients, item: Row, expanded: boolean, paging?: Paging): Promise<Detail> {
  return readPages(paging ?? {}, async reader => ({ ...await readDetail(client, item, expanded, reader), pages: reader.pages }));
}

async function readDetail(client: Clients, item: Row, expanded: boolean, reader: PageReader): Promise<Detail> {
  const { target, project, id: task } = item;
  const scope = { project, task };
  const sections: Detail["sections"] = [];
  const limit = READER_LIMIT;
  // Each item of a page has one section, named by the identity of the item.
  function finish(page: PageKey, start: number, identities: readonly (string | undefined)[]) {
    identities.forEach((identity, i) => Object.assign(sections[start + i], { page, key: JSON.stringify([page, identity]), position: i + 1 }));
    more(page);
  }
  function more(page: PageKey) {
    if (hasMore(reader.pages, page)) sections.push({ label: "", body: "Load more", open: { kind: "more", page }, page, key: JSON.stringify([page]) });
  }
  async function timeline(page: "flowEvents" | "timeline") {
    const filter = page === "flowEvents" ? { groups: ["flows"] } : { descendants: true };
    const events = await reader.read(page, cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In,
      { ...scope, cursor, limit, ...filter })));
    showEvents(events, page, page === "timeline" ? "Timeline" : "Flow timeline");
  }
  function showEvents(events: Event[], page: PageKey, label: string) {
    const start = sections.length;
    for (const event of events) add(label, (event.recordedAt ? clockLabel(event.recordedAt) + "  " : "") + eventSentence(event));
    finish(page, start, events.map(event => event.eventId));
  }
  function add(label: string, body: string | undefined, markdown?: boolean, location?: boolean) {
    if (body) sections.push({ label, body, markdown, location });
  }
  function addFact(fact: FactKey, label: string, body: string | undefined, markdown?: boolean) {
    if (body) sections.push({ label, body, markdown, fact });
  }
  const addFlow = (chip: Chip) => sections.push({ label: "Flow", body: chipText(chip), chip, fact: "flow" });
  // The preview of a flow says what its sections do, except the rounds in progress and the hour of the deadline; that of a task only the state and the key.
  async function addFlowDetail(flow: Flow, previewed: boolean) {
    const put = previewed ? addFact : (_fact: FactKey, ...section: Parameters<typeof add>) => add(...section);
    if (flow.wait) put("wait", "Waiting for", waitDetail(flow.wait, FIELD_GAP));
    const texts: Partial<Record<(typeof FLOW_TEXTS)[number], string>> = {};
    for (const key of FLOW_TEXTS) {
      texts[key] = await complete(client, project, task, flow.continuations, key, flow[key]);
      put(key, capitalised(key), texts[key], true);
    }
    if (flow.budget) {
      const { used, cap, open, deadline } = flow.budget;
      const text = budgetDetail(used, cap, open) + (deadline ? "  " + dateTimeLabel(deadline) : "");
      if (open || deadline) add("Budget", text);
      else put("budget", "Budget", text);
    }
    for (const pass of flow.openPasses) add("Pass " + pass.round, pass.key + "  " + pass.assignment);
    return flow.with(texts);
  }
  function addFailure(source: UnreadableSource) {
    addFact("error", "Cause", source.cause);
    addFact("retry", "Fix", source.fix);
    sections.push({ label: "Retry", body: "", retry: "key" });
  }
  switch (target.kind) {
    case "project":
      if (target.failure) addFailure(target.failure);
      break;
    case "unavailable":
      return unavailableDetail(target.sources);
    case "task": {
      const record = await readTask(client, project, task, reader);
      const t = record.task;
      const tabs: NonNullable<Detail["tabs"]> = [];
      let from = 0;
      function tab(label: TaskTab, count?: bigint) {
        const entries = sections.slice(from);
        if (label === "Files" && reader.pages.files) {
          const files = fileRows(project, reader.pages.files.items);
          entries.forEach((section, i) => {
            if (section.position) entries[i] = { ...section, file: files[section.position - 1] };
          });
        }
        if (label === "Log") entries.forEach((section, i) => {
          if (section.position) entries[i] = { ...section, log: reader.pages.logs!.items[section.position - 1] };
        });
        tabs.push({ label, count, sections: entries });
        from = sections.length;
      }
      if (t.archived || t.ancestorHistorical) addFact("read only", "Read only", "Historical branch");
      if (t.archive) {
        const { disposition, author, previousStatus } = t.archive;
        const by = author ? " by " + actorLabel(author) : "";
        addFact("archived", "Archived", "Archived as " + capitalised(disposition) + by
          + ". It returns as " + STATUS_LABELS[previousStatus] + ".", true);
      }
      if (t.parent) sections.push({ key: "parent", label: "Parent", body: t.parent + "  " + (t.parentTitle ?? ""),
        open: { kind: "parent", project, id: t.parent, title: t.parentTitle ?? t.parent } });
      addFact("assignee", "Assignee", t.assignee);
      if (t.tags.length) addFact("tags", "Tags", formatTagList(t.tags));
      addFact("next", "Next step", t.next, true);
      addFact("description", "Description", t.desc, true);
      add("Acceptance", t.acceptance, true);
      addFact("severity", "Severity", t.severity === undefined ? undefined : capitalised(t.severity));
      addFact("blocking", "Blocking", t.blocking === undefined ? undefined : yesNoLabel(t.blocking));
      add("Evidence", t.evidence, true);
      add("PR URL", t.prUrl);
      add("Position", t.position);
      add("Working revision", t.workingRevision);
      if (t.type_ === "decision") {
        if (t.answer !== undefined) {
          addFact("answer", t.chosenOption ? "Answer #" + t.chosenOption : "Written answer", t.answer, true);
          addFact("reason", "Reason", t.reason, true);
          addFact("by", "By", actorLabel(t.answerer));
        }
      }
      if (record.children.length) sections.push({ label: "Subtasks", body: "[" + t.counts.childDone + "/" + t.counts.childTotal + "]", heading: true });
      const childrenStart = sections.length;
      for (const child of record.children) {
        sections.push({ label: "Subtask", body: child.id + "  " + chipText(taskRow(child).chip) + "  " + child.title,
          open: { kind: "subtask", project, id: child.id, title: child.title } });
      }
      finish("children", childrenStart, record.children.map(child => child.id));
      if (record.links.length) sections.push({ label: "Links", body: String(t.counts.links), heading: true });
      const linksStart = sections.length;
      for (const { edge, peer: { id, title } } of record.links) {
        sections.push({ label: linkLabel(edge, t.id), body: id, open: { kind: "link", project, id, title } });
      }
      finish("links", linksStart, record.links.map(({ edge }) => linkIdentity(edge)));
      if (record.notes.length) sections.push({ label: "Notes", body: String(t.counts.notes), heading: true });
      const notesStart = sections.length;
      record.notes.forEach((body, i) => sections.push({ label: "Note", body, markdown: true, note: reader.pages.notes!.items[i] }));
      finish("notes", notesStart, record.notes.map((_, i) => reader.pages.notes!.items[i].eventId));
      tab("Work");
      if (t.type_ !== "decision" && (t.branchCounts.decisions !== 0n || reader.pages.decisions)) {
        const decisions = await reader.read("decisions", cursor => client.decisions.taskDecisionsJson(input(DecisionService.methods.taskdecisions.In,
          { ...scope, cursor, limit })));
        if (decisions.length) {
          sections.push({ label: "Decisions", body: String(t.branchCounts.decisions), heading: true });
          addFact("decisions", "Open decisions", t.branchCounts.openDecisions + " in this branch");
        }
        const decisionsStart = sections.length;
        for (const child of decisions) {
          const status = displayStatus({ type: "decision", status: child.status, resolution: child.resolution });
          sections.push({ label: "Decision", body: child.id + "  " + chipText(statusChip(status)) + "  " + child.title,
            open: { kind: "decision", project, id: child.id, title: child.title } });
        }
        finish("decisions", decisionsStart, decisions.map(child => child.id));
      }
      tab("Decisions", t.branchCounts.decisions);
      if (t.branchCounts.artifacts !== 0n || reader.pages.files) {
        const files = await reader.read("files", cursor => client.artifacts.artifactListJson(input(ArtifactService.methods.artifactlist.In,
          { project, task, cursor, limit })).then(scopedPage));
        if (files.length) sections.push({ label: "Files", body: String(t.branchCounts.artifacts), heading: true });
        const filesStart = sections.length;
        for (const file of files) add("File", file.name + "  " + revisionLabel(file.revision) + "  " + file.source);
        finish("files", filesStart, files.map(file => JSON.stringify([file.taskId, file.name])));
      }
      tab("Files", t.branchCounts.artifacts);
      if (!t.parent && t.type_ !== "decision" && t.counts.logs > 0n) {
        const entries = await reader.read("logs", cursor => client.activity.timelineJson(input(ActivityService.methods.timeline.In,
          { ...scope, event: ["log"], cursor, limit })));
        sections.push({ label: "Log", body: String(t.counts.logs), heading: true });
        const logsStart = sections.length;
        for (const entry of entries) add("Log", await entryText(client, project, task, entry), true);
        finish("logs", logsStart, entries.map(entry => entry.eventId));
      }
      if (!t.parent) tab("Log", t.counts.logs);
      // A row from a list carries the served flow state; a row opened from an event does not, and the status then says "absent".
      let shownFlow: Detail["flow"];
      if (item.flow !== NO_FLOW) {
        const { flow } = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, scope));
        if (flow.state !== NO_FLOW) {
          addFlow(flowChip(flow.state, flow.state === "waiting" && flow.wait?.key ? waitLabel(flow.wait.key) : undefined));
          shownFlow = await addFlowDetail(flow, false);
          await timeline("flowEvents");
        }
      }
      if (shownFlow) tab("Flow");
      await timeline("timeline");
      tab("Timeline");
      return { record, sections, flow: shownFlow, tabs: t.type_ === "decision" ? undefined : tabs };
    }
    case "flow": {
      const { flow } = await client.flows.flowStatusJson(input(FlowService.methods.flowstatus.In, scope));
      addFlow(flowChip(flow.state));
      const shown = await addFlowDetail(flow, true);
      await timeline("flowEvents");
      return { flow: shown, sections };
    }
    case "file": {
      const { name, taskId, revision } = target.file;
      const request = (cursor: string | undefined) => client.artifacts.artifactShowJson(input(ArtifactService.methods.artifactshow.In,
        { project, name, task: taskId, revision, versions: true, limit: REVISION_LIMIT, cursor }));
      let file = target.file;
      const [versions, holder] = await Promise.all([
        reader.read("revisions", async cursor => {
          const part = await request(cursor);
          file = part.artifact;
          return { items: file.versions ?? [], nextCursor: part.nextCursor, unavailable: [] };
        }),
        taskId === undefined ? undefined : client.tasks.taskShowJson(input(TaskService.methods.taskshow.In, { project, task: taskId })),
      ]);
      const describe = (version: Pick<Artifact, "revision" | "source" | "size" | "sha256">, put: typeof addFact) => {
        put("revision", revisionLabel(version.revision), version.source);
        put("size", "Size", sizeLabel(version.size));
        if (version.sha256) add("Hash", hashLabel(version.sha256, true));
      };
      if (file.revision === undefined) throw new Error("Missing file detail");
      describe(file, addFact);
      addFact("versions", "Versions", fileVersions(target.file, reader.pages.revisions));
      sections.push({ label: "Location", body: file.location, location: true, fact: "source" });
      for (const [i, version] of versions.entries()) {
        if (version.revision === file.revision) continue;
        const start = sections.length;
        describe(version, (_fact, label, body) => add(label, body));
        for (let j = start; j < sections.length; j++) sections[j].page = "revisions";
        Object.assign(sections[start], { key: JSON.stringify(["revisions", String(version.revision)]), position: i + 1 });
      }
      more("revisions");
      return { sections, file, taskTitle: holder?.task.title };
    }
    case "event": {
      const e = target.event;
      add("When", e.recordedAt ? dateTimeLabel(e.recordedAt) : undefined);
      add("Time (UTC)", e.recordedAt);
      add("Revision", e.revision === undefined ? undefined : revisionLabel(e.revision));
      add("By", actorLabel(e.author));
      add("Task", e.taskTitle);
      if (e.type_.startsWith("artifact_")) addFact("category", "Event", eventName(e));
      add("Status", e.newStatus);
      // A Timeline pin reads the original event, not a second Baboon payload.
      const full = expanded && e.cursor;
      const fields: Record<string, unknown> = full
        ? JSON.parse(await remainder(client, project, e.taskId, full))
        : { description: e.description, reason: e.reason, ...e.payload?.toJSON() };
      if (!expanded && e.payload) {
        if ("patch" in e.payload && e.payload.patch) {
          const changed = Object.entries(e.payload.patch.toJSON()).filter(([, v]) => v !== undefined);
          add("Changed", changed.map(([k]) => eventLabel(k).toLowerCase()).join(", "));
        }
        if ("artifactChange" in e.payload) add("File", e.payload.artifactChange.name);
        if ("link" in e.payload) {
          add("Relation", e.payload.link.relation);
          add("Source", e.payload.link.source);
          add("Target", e.payload.link.target);
        }
      }
      function field(key: string, label: string, value: unknown) {
        if (Array.isArray(value)) {
          if (!value.length) add(label, "[]");
          value.forEach((entry, index) => field(key, label + " " + (index + 1), entry));
        } else if (value && typeof value === "object") {
          const record = "toJSON" in value && typeof value.toJSON === "function" ? value.toJSON() : value;
          const entries = Object.entries(record).filter(([, v]) => v !== undefined);
          // Tag-only edits carry the changes beside an empty patch.
          if (!entries.length && key !== "patch") add(label, "{}");
          for (const [name, entry] of entries) field(name, label + " · " + eventLabel(name), entry);
        } else {
          const prose = ["text", "description", "desc", "reason", "answer", "question", "options", "checkpoint", "outcome", "assignment", "result"].includes(key);
          add(label, String(value), prose);
        }
      }
      for (const [key, value] of Object.entries(fields)) {
        if (value === undefined || ["project", "type", "task_id", "recorded_at", "new_status"].includes(key)) continue;
        if ((key === "description" || key === "title" || key === "question") && value === item.title) continue;
        const label = eventLabel(key);
        if (Array.isArray(value) && ["Tags", "Tags added", "Tags removed"].includes(label)) add(label, formatTagList(value));
        else if (expanded || typeof value !== "object") field(key, label, value);
      }
      break;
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
      add("Match", text);
      break;
    }
  }
  return { sections };
}
