use crate::ledger::paging::{MAX_CURSOR_BYTES, token};
use anyhow::{Result, ensure};
use serde_json::{Value, json};

fn continuation(value: impl serde::Serialize) -> Result<String> {
    let encoded = token(value);
    ensure!(
        encoded.len() <= MAX_CURSOR_BYTES,
        crate::error::Refusal::CONTINUATION_TOO_LONG
    );
    Ok(encoded)
}

pub(in crate::ledger) fn page_output(result: &mut Value, scope: &str) -> Result<()> {
    if let Some(c) = result.get_mut("next_cursor").filter(|c| !c.is_null()) {
        *c = continuation((scope, c.take()))?.into();
    }
    Ok(())
}

pub(in crate::ledger) fn continuations(item: &mut Value) -> Result<()> {
    if let Some(parts) = item.get_mut("continuations").and_then(Value::as_array_mut) {
        for p in parts {
            let cursor = continuation(("field", &*p))?;
            *p = json!({"field":p["field"],"encoding":p["encoding"],"offset":p["offset"],"total":p["total"],"cursor":cursor});
        }
    }
    Ok(())
}

pub(in crate::ledger) fn context_output(page: &mut Value) -> Result<()> {
    continuations(&mut page["task"])?;
    continuations(&mut page["flow"])?;
    page["history_cursor"] = continuation(("task_history", &page["history_cursor"]))?.into();
    page_output(page, "task_context")
}

pub(in crate::ledger) fn context_page_bytes(project: &str, page: &Value) -> Result<usize> {
    let mut output = page.clone();
    output["project"] = project.into();
    context_output(&mut output)?;
    Ok(serde_json::to_vec(&output)?.len())
}
