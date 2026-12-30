import { stripTerminalSequences } from "@earendil-works/pi-tui";
import { EventData_FlowChange, EventData_Pass, EventData_Update, type ContextFlow, type ContextPass, type Event } from "ori-api";

const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const UNKNOWN = "—";

export const STATES: Readonly<Record<string, string>> = { running: "● Running", waiting: "◐ Waiting", paused: "◇ Paused" };

function duration(ms: number | undefined) {
  if (ms === undefined) return UNKNOWN;
  if (ms === 0) return "0s";
  if (ms < SECOND) return "<1s";
  if (ms < MINUTE) return Math.floor(ms / SECOND) + "s";
  const minutes = Math.floor(ms % HOUR / MINUTE);
  return (ms >= HOUR ? Math.floor(ms / HOUR) + "h" : "") + (minutes ? minutes + "m" : "");
}

function transition(state: string, type: string) {
  if (state === "absent" && type === "flow_start") return "running";
  if (state === "running" && type === "flow_await") return "waiting";
  if (state === "running" && type === "flow_pause") return "paused";
  if ((state === "waiting" || state === "paused") && type === "flow_resume") return "running";
  return undefined;
}

function reviews(events: Event[], finalLens: string | undefined) {
  const lenses = new Set<string>();
  // A repeated verdict can omit the flattened review. Never use a later lens edit for an earlier vote.
  let taskLens = events.some(e => e.payload instanceof EventData_Update && e.payload.patch.lens) ? undefined : finalLens;
  let count = 0;
  let rechecks = 0;
  let missing = false;
  for (const { type_, payload, verdict, newVerdict, lens } of events) {
    const patch = payload instanceof EventData_Update ? payload.patch : undefined;
    if (patch?.lens) taskLens = patch.lens.value;
    else if (patch && lens !== undefined) taskLens = lens;
    const vote = type_ === "log" ? verdict : patch?.verdict?.value ?? newVerdict;
    if (!vote) continue;
    count++;
    const name = (type_ === "log" ? lens : taskLens)?.trim();
    if (!name) {
      missing = true;
      continue;
    }
    if (lenses.has(name)) rechecks++;
    lenses.add(name);
  }
  if (missing && count > 1) return `${count} · ${UNKNOWN} rechecks`;
  return `${count} · ${rechecks} recheck${rechecks === 1 ? "" : "s"}`;
}

function activity(events: Event[], flow: ContextFlow, passes: ContextPass[] | undefined, now: number) {
  const first = events[0];
  if (first.type_ !== "flow_start" || !(first.payload instanceof EventData_FlowChange) || !first.payload.instance) return;
  const start = Date.parse(first.recordedAt ?? "");
  let previous = start;
  let since: string | undefined;
  let state = "absent";
  let waiting = 0;
  let paused = 0;
  let active = 0;
  const open = new Map<string, bigint>();
  const rounds = new Set<string>();
  let matched = true;
  function advance(time: number) {
    const span = time - previous;
    if (state === "waiting") waiting += span;
    if (state === "paused") paused += span;
    // A reservation may span pauses and other reservations. Charge the span once.
    if (open.size) active += span;
    previous = time;
  }
  for (const { type_, recordedAt, payload } of events) {
    const time = Date.parse(recordedAt ?? "");
    if (time > now) return;
    if (!type_.startsWith("flow_") || type_ === "flow_budget_adopt") continue;
    if (!Number.isFinite(time) || time < previous) return;
    advance(time);
    if (payload instanceof EventData_Pass) {
      const { key, round } = payload;
      if (type_ === "flow_pass_reserve") {
        const token = `${key}:${round}`;
        if (state !== "running" || !key || round <= 0n || open.has(key) || rounds.has(token)) matched = false;
        open.set(key, round);
        rounds.add(token);
      } else if (type_ === "flow_pass_finish" && open.get(key) === round) open.delete(key);
      else matched = false;
    } else {
      const next = transition(state, type_);
      if (!next || !(payload instanceof EventData_FlowChange) || payload.instance !== first.payload.instance ||
          payload.previousState !== state || payload.state !== next) return;
      state = next;
      since = recordedAt;
    }
  }
  if (state !== flow.state || since !== flow.since) return;
  advance(now);
  const confirmed = matched && passes && passes.length === open.size &&
    passes.every(pass => !pass.keyTruncated && open.get(pass.key) === pass.round);
  return { elapsed: now - start, waiting, paused,
    active: confirmed ? active : undefined, rounds: confirmed ? rounds.size : undefined };
}

function waitText(flow: ContextFlow, field: "key" | "reason") {
  const text = stripTerminalSequences(flow.wait?.[field] ?? "").replace(/[\s\p{Cc}\p{Bidi_Control}]+/gu, " ").trim();
  return flow.continuations?.some(part => part.field === "/wait/" + field) ? text + "…" : text;
}

export interface Observation {
  task: string;
  lens: string | undefined;
  flow: ContextFlow;
  findings: number | undefined;
  passes: ContextPass[] | undefined;
  events: Event[] | undefined;
}

export function flowLines({ task, lens, flow, findings, passes, events }: Observation, now: number) {
  const totals = events && activity(events, flow, passes, now);
  const review = events && totals ? reviews(events, lens) : UNKNOWN;
  const rounds = totals?.rounds;
  const local = `${rounds ?? UNKNOWN} local round${rounds === 1 ? "" : "s"}`;
  const lines = [`${task} ${STATES[flow.state]} · ${local} · ${passes?.length ?? UNKNOWN} open`];
  if (flow.budget) {
    const { used, cap, adopted } = flow.budget;
    const root = (task === flow.budgetRoot ? "root " : "shared ") + flow.budgetRoot;
    lines.push(`Budget ${used}${cap === undefined ? "" : "/" + cap}r · ${root} · ${adopted ?? UNKNOWN} adopted`);
  }
  lines.push(`Elapsed ${duration(totals?.elapsed)} · waiting ${duration(totals?.waiting)} · paused ${duration(totals?.paused)}`,
    `Pass activity ${duration(totals?.active)}` + (totals?.active === undefined ? "" : " · overlaps counted once"),
    `Reviews ${review} · ${findings ?? UNKNOWN} open finding${findings === 1 ? "" : "s"}`);
  if (flow.state === "waiting") {
    const key = waitText(flow, "key");
    const reason = waitText(flow, "reason") || UNKNOWN;
    lines.push("await: " + (key || reason));
    if (key) lines.push("Reason: " + reason);
  }
  return lines;
}
