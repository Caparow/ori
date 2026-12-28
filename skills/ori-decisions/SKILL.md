---
name: ori-decisions
description: Ask, answer and reopen owner decisions in Ori.
---

# Ori decisions

1. **Resolve.** `project_resolve {"directory":"/work/app"}` and `project_list`. Disambiguate via `task_projects {"all":true,"task":"APP-T-1"}`. Stop ambiguous writes. Resolve and refresh. Supply exact absolute `project` on scoped calls and applicable `task` ID.
2. **Restore.** Start/resume via `recap {"task":"APP-T-1","descendants":true}`, `task_show`, `task_history`, `artifact_list` and `task_decisions {"task":"APP-T-1","state":"any"}`. Reuse answers and pending questions. `direct:true` requires task, includes its immediate decisions and itself if a decision.
3. **List.** `task_decisions {"all":true,"state":"open","interleave":true}` lists oldest first across projects. For sequential pages substitute canonical `project_order` for interleave. Check `next_project` and `unavailable`. Follow non-null `next_cursor` as `cursor` with unchanged filters. Restart stale queries.
4. **Attribute.** Ask as agent with `author` `{"kind":"agent","agent":"sam","session":"s3"}`. Record owner content verbatim only under `{"kind":"owner"}`. Split mixed writes.
5. **Guard.** Use current `if_revision` on existing items. Reuse `request_key` only for identical retries. On conflict/interruption refresh assignment, options, state and revision. Yield to active assignees. Reconcile changed choices before writing.
6. **Prepare.** `task_add {"type":"decision","parent":"APP-T-1","title":"Decision: Retry limit?","options":["Three","Two"]}`. Order nonblank options recommendation first. Omit for written answers. On open `task_update` omission preserves options, `{"options":[]}` clears them.
7. **Check.** On `desc_truncated`, truncated `option_previews` or missing choices against `options_total`, use `task_show` then join pinned `task_read` continuations through `eof` before parsing `/options`. Confirm current options and answer state.
8. **Ask.** For pending answers requiring running flows to wait, first `flow_await {"reason":"Retry limit","wait_key":"limit7"}` with fresh key. Preserve pending waits. Present question and choices. Block only dependent work. Hand off project, decision ID, flow task ID and key.
9. **Answer.** Verify explicit reply against current options. `task_answer {"task":"APP-Q-7","answer":1,"if_revision":9,"author":{"kind":"owner"}}` selects one-based option 1 despite duplicate labels. Strings record literal text. Include stated `reason`. Verify closure. Revisit via `task_reopen` with reason. History retains answers.
10. **Resume.** Check `task_show` answer and `flow_status` separately. Never await answered decisions or repeat completed resumes. Only for that outstanding key use `flow_resume {"wait_key":"limit7","answer":"Three"}` on its flow task with current flow revision. Verify running state.
