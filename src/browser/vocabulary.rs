use crate::{
    presentation::*,
    vocabulary::{
        ARCHIVE_DISPOSITIONS, CLOSE_DISPOSITIONS, CREATED_GROUPS, FINDING_SEVERITIES,
        TIMELINE_EVENTS,
    },
};
use serde_json::{Value, json};

pub(crate) fn module() -> String {
    fn labels(items: &[(&str, &str)]) -> Value {
        Value::Object(
            items
                .iter()
                .map(|(key, label)| (key.to_string(), json!(label)))
                .collect(),
        )
    }
    let states: Vec<_> = STATUS
        .iter()
        .map(|&(key, label, _, _)| (key, label))
        .collect();
    let decisions: Vec<_> = DECISION_STATES
        .iter()
        .map(|&(key, label, _, _)| (key, label))
        .collect();
    let closures: Vec<_> = CLOSURE_STATES
        .iter()
        .map(|&(key, label, _, _)| (key, label))
        .collect();
    let glyphs: Vec<_> = status_rows()
        .map(|&(key, _, glyph, _)| (key, glyph))
        .collect();
    let flow_glyphs: Vec<_> = FLOW_GLYPHS
        .iter()
        .map(|&(key, glyph, _)| (key, glyph))
        .collect();
    let mut module = String::new();
    module.push_str(&format!(
        "export const timelineTypes = {};\n",
        json!(TIMELINE_EVENTS)
    ));
    for (name, values) in [
        ("status", states.as_slice()),
        ("statusGlyphs", glyphs.as_slice()),
        ("flowGlyphs", flow_glyphs.as_slice()),
        ("events", EVENTS),
        ("eventVerbs", EVENT_VERBS),
        ("decisionEventVerbs", DECISION_EVENT_VERBS),
        ("ownerEventVerbs", OWNER_EVENT_VERBS),
        (
            "createdGroups",
            &[
                ("decision", CREATED_GROUPS.decision),
                ("other", CREATED_GROUPS.otherwise),
            ],
        ),
        ("decisions", decisions.as_slice()),
        ("closures", closures.as_slice()),
        ("kinds", KINDS),
        ("relations", RELATIONS),
        ("flows", FLOWS),
        ("actions", ACTIONS),
    ] {
        module.push_str(&format!("export const {name} = {};\n", labels(values)));
    }
    for (name, values) in [
        ("closeDispositions", CLOSE_DISPOSITIONS),
        ("archiveDispositions", ARCHIVE_DISPOSITIONS),
        ("findingSeverities", FINDING_SEVERITIES),
    ] {
        module.push_str(&format!("export const {name} = {};\n", json!(values)));
    }
    module.push_str(&format!("export const taskView = {};\n", json!(TASK_VIEW)));
    module.push_str(&format!(
        "export const spinFrames = {};\n",
        json!(SPIN_FRAMES)
    ));
    let groups: Vec<_> = TIMELINE_GROUPS
        .iter()
        .map(|group| {
            json!({"key": group.key, "label": group.label, "events": group.events, "default": group.default})
        })
        .collect();
    module.push_str(&format!(
        "export const timelineGroups = {};\n",
        json!(groups)
    ));
    module.push_str(r#"export function displayStatus(row) {
  if (typeof row.status !== "string") return undefined;
  if (row.type === "decision") return row.resolution ?? (row.status === "closed" ? "answered" : "open");
  return row.status === "closed" && row.disposition === "rejected" ? "rejected" : row.status;
}
export function authorLabel(value) {
  if (!value) return "Unknown";
  if (value.kind === "owner") return "Owner";
  if (typeof value.agent === "string" && typeof value.session === "string") return value.agent + " (session " + value.session + ")";
  return "Unknown";
}
export function timestamp(value, now = Date.now()) {
  if (!value) return "Undated";
  const instant = new Date(value);
  if (!value.includes("T") || Number.isNaN(instant.getTime())) return value;
  const exact = new Intl.DateTimeFormat("en-GB", {timeZone:"UTC",day:"numeric",month:"short",year:"numeric",
    hour:"2-digit",minute:"2-digit",hourCycle:"h23"}).formatToParts(instant).map(part => part.type === "month" ? part.value.slice(0, 3)
      : part.type === "literal" ? part.value.replace(",","") : part.value).join("");
  const seconds = Math.max(0, Math.floor((now - instant.getTime()) / 1000));
  const ago = seconds < 60 ? "just now" : seconds < 3600 ? Math.floor(seconds / 60) + " min ago"
    : seconds < 86400 ? Math.floor(seconds / 3600) + " h ago" : Math.floor(seconds / 86400) + " d ago";
  return exact + " (" + ago + ")";
}
"#);
    module
}
