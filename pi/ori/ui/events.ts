import { EventData_Pass, EventData_Relation, EventData_Transition, EventData_Update, type Event } from "ori-api";
import { EVENT_LABELS, type Chip, DECISION_EVENT_VERBS, EVENT_VERBS, OWNER_EVENT_VERBS, actorLabel, displayStatus, capitalised, statusChip, linkLabel, linkPeer } from "./vocabulary.js";
import { PROJECT_OWNER } from "./page.js";

export function eventLabel(key: string) {
  const words = key.replaceAll("_", " ").replace(/([a-z])([A-Z])/g, "$1 $2").toLowerCase();
  return words === "desc" ? "Description" : capitalised(words);
}

// Event types the daemon lists beside its link events; they read as the link events.
const LINK_EVENT_TYPES: Readonly<Record<string, string>> = { link: "task_link", unlink: "task_unlink" };
// The event names no other end of the link, so the sentence says only which side it was.
const LINK_TARGETS: Readonly<Record<string, string>> = { task_link: " to another task", task_unlink: " from another task" };

function tagEdit({ patch, tagsAdded = [], tagsRemoved = [] }: EventData_Update): string | undefined {
  if (Object.values(patch.toJSON()).some(value => value !== undefined)) return;
  const preview = (tags: string[], sign = "", limit = 3) => tags.slice(0, limit).map(tag => sign + "#" + tag).join(", ")
    + (tags.length > limit ? " +" + (tags.length - limit) + " more" : "");
  if (tagsAdded.length && tagsRemoved.length) {
    return "updated tags (" + preview(tagsAdded, "+", 2) + ", " + preview(tagsRemoved, "-", 2) + ") on";
  }
  const tags = tagsAdded.length ? tagsAdded : tagsRemoved;
  if (!tags.length) return;
  return (tagsAdded.length ? "added " : "removed ") + (tags.length === 1 ? "tag " : "tags ") + preview(tags)
    + (tagsAdded.length ? " on" : " from");
}

// A change to a known status, or a verb with the file or pass it names and the preposition before the record.
export type EventAction = { from?: Chip; to: Chip } | { verb: string; name?: string; preposition?: string };

const UNKNOWN_ACTOR = "Unknown actor";

export interface EventParts {
  actor: string;
  action: EventAction;
  target: string;
  link: boolean;
}

const statusOf = (status: string, disposition: string | undefined) => statusChip(displayStatus({ type: "task", status, disposition }));

function eventAction(event: Event, type: string): EventAction {
  if (type === "status" && event.newStatus) {
    const disposition = event.payload instanceof EventData_Transition ? event.payload.patch?.disposition : undefined;
    return { from: event.previousStatus ? statusOf(event.previousStatus, event.previousDisposition) : undefined, to: statusOf(event.newStatus, disposition) };
  }
  const verb = (event.author?.kind === "owner" ? OWNER_EVENT_VERBS[type] : undefined)
    ?? (event.taskType === "decision" ? DECISION_EVENT_VERBS[type] : undefined) ?? EVENT_VERBS[type];
  if (verb === undefined) return { verb: eventLabel(type).toLowerCase() };
  if (type === "updated" && event.payload instanceof EventData_Update) return { verb: tagEdit(event.payload) ?? verb };
  if (type.startsWith("artifact_")) {
    const name = event.artifact?.name ?? (event.payload && "artifactChange" in event.payload ? event.payload.artifactChange.name : "");
    return { verb, name, preposition: type === "artifact_remove" ? "from" : "on" };
  }
  if (type.startsWith("flow_pass_")) {
    if (!(event.payload instanceof EventData_Pass)) throw new Error("Invalid pass event");
    return { verb, name: event.payload.key, preposition: "on" };
  }
  return { verb };
}

// A link reads from the side of the record it was made on; an event without the link says only which record that was.
function linkTarget(event: Event, type: string): string {
  const id = event.originalOwner ?? event.taskId ?? PROJECT_OWNER;
  if (!(event.payload instanceof EventData_Relation)) return id + LINK_TARGETS[type];
  const { link } = event.payload;
  if (id !== link.source && id !== link.target) return id + " (direction unknown: " + link.source + ", " + link.target + ")";
  return [id, linkLabel(link, id).toLowerCase(), linkPeer(link, id)].join(" ");
}

export function eventParts(event: Event): EventParts {
  const type = LINK_EVENT_TYPES[event.type_] ?? event.type_;
  const link = type in LINK_TARGETS;
  return { actor: event.author ? actorLabel(event.author) : UNKNOWN_ACTOR, action: eventAction(event, type), target: link ? linkTarget(event, type) : event.taskId ?? PROJECT_OWNER, link };
}

export function actionText(action: EventAction): string {
  if ("to" in action) return "changed status " + (action.from ? "from " + action.from.word + " " : "") + "to " + action.to.word + " on";
  return [action.verb, action.name, action.preposition].filter(part => part !== undefined).join(" ");
}

// An event reads as actor, action, record (S30).
export function eventSentence(event: Event): string {
  const { actor, action, target } = eventParts(event);
  return [actor, actionText(action), target].join(" ");
}

export const eventName = (event: Event) => event.type_ === "created" && event.taskType === "decision"
  ? "Decision created" : EVENT_LABELS[event.type_] ?? eventLabel(event.type_);
