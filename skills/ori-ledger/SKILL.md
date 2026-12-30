---
name: ori-ledger
description: Track and resume project work with Ori MCP.
---

# Ori ledger

## Shared procedure

1. **Resolve.** `project_resolve {"directory":"/work/app/src"}`, `project_list`. Disambiguate IDs via `task_projects {"all":true,"task":"APP-T-1"}`. Stop ambiguous writes. Resolve exact root, then refresh. `project_add {"project":"/work/app","key":"APP"}` registers. `project_remove` unregisters without deleting files. For migration use `ori-import`.
2. **Attribute.** Examples omit shared arguments. Scoped reads/writes require absolute `project` and applicable public `task` ID. Include `author` only on task/flow writes and artifact publication/edits/removal. Agent actions use `{"kind":"agent","agent":"sam","session":"s3"}` (CLI `--author sam --session s3`). Preserve owner instructions, requirements, corrections and answers verbatim under `{"kind":"owner"}` (CLI `--owner`). Split mixed writes.
3. **Restore.** On start, resume or compaction read `recap {"task":"APP-T-1","descendants":true}` first, or project alone. Preserve supplied instructions, evidence and approvals at intake and before handoff. Recap omits imports and most agent events. For full restoration read `task_show` including ordered requirements, `task_history`, `task_decisions`, `task_links`, `flow_status`, `artifact_list` and root `timeline {"event":["note","log"]}`. Check files against checkpoint. Use full restoration on resume, interruption, compaction or incomplete evidence; only fresh, unambiguous small-change intake can use the narrower read below.
4. **Find.** Check `project_status`, `task_list {"view":"all","words":"retries","tag":["client"],"tree_context":true}` and `search_query {"text":"timeout"}`. `words` matches all ID/title words, `text` includes notes. Returned `context:true` marks ancestors only. `parent` selects direct children, `task` the subtree. Check `partial`, `unavailable_count` and `unavailable`. Follow non-null `next_cursor` as `cursor` with unchanged filters even after empty pages. Restart stale queries. Join truncated `task_read` continuations through `eof` before parsing. Follow `search_read` with project and hit through null `next_offset`.
5. **Select.** Reuse matches. One bounded result needs one item unless children need separate assignment or verification. Example via `parent` under `task` APP-T-1
   - Release `milestone` APP-M-2 contains `sub_task` APP-S-3 (`Research: Timeout retries`) and `pull_request` APP-P-4 (patch with `pr_url`).
   - Under affected work add `defect` (failure), `backlog_item` (proposal) or `decision` (owner choice).
   - Title every new task, including each child, `<what>: <description>` or `<what>: <qualifier> - <description>`. Name the work first. Omit ` - ` without a qualifier such as type or component. Set `type` and each child's `parent` separately. Keep task IDs, hierarchy numbering and status labels out of titles.
   - Examples include `Bug: Sync - Duplicate rows`, `Feature: CSV export`, `Defect: Cache - Stale entry`, `Plan: Storage migration`, `Design: API - Pagination`, `Refactor: Parser - Split lexer`, `Review: Retry limits`, `Research: Timeout retries`.
   - `task_add {"type":"task","title":"Feature: Client - Bound retries","tags":["client"],"acceptance":"Three attempts on timeout"}`. Keep returned IDs. Reuse `task_tags` across branches. Filter `{"tag":["client","retry"]}` requiring both. Replace `tags` (`[]` clears) or use disjoint `add_tags` and `remove_tags`.
6. **Claim.** Check assignment and activity. Resolve uncertainty. Yield to other active assignees. Supply current `if_revision` where supported. `task_update {"task":"APP-T-1","assignee":"sam","status":"in-progress","if_revision":7}`. Verify via `task_show`. Reuse `request_key` only for identical retries. On conflict/interruption refresh assignment, state and revision. Reconcile changes before retrying with fresh keys.
7. **Work.** Execute simple work directly. Otherwise choose only requested cases. Record results via `task_note`. Use `task_log` only on top-level tasks, citing child IDs and pinned evidence. Route unresolved owner choices through `ori-decisions`. Mark dependent work `blocked` with reason and decision ID. Continue independent work.
8. **Handoff.** Checkpoint interruptions, preserving pending waits and pass keys. Set suspended tasks `paused` with reason and `next`. Pause a running flow only when suspending it. Hand off project, IDs, assignment, state, revision, evidence, blockers and next step.
9. **Finish.** Workers report results. Coordinator checks revision, children, decisions and reviews. Before acceptance inspect project-wide `task_list {"view":"findings","blocking":true}` for open blockers by affected target, including external findings. Finish passes and flows. Close authorized work via `task_update {"status":"closed","disposition":"completed","next":null}`. Use `rejected` with rejection reason. Verify stored outcome. When authorized reopen ordinary closed tasks via `task_update`, archived roots or answered decisions via `task_reopen`.

## Small change

Use this path only for a known, local, reversible change with clear acceptance criteria and checks. Apply `review-policy` and `review-loop`: one coordinator owns transitions and reviewers are independent of the authors of what they assess, including tests and fixes. Escalate to the regular loop for ambiguity, shared contracts, migrations, cross-component risks, substantive findings or changed premises. Keep the existing records, limits and owner authority when escalating.

1. **Restore and claim.** Start with `recap` once the exact scope is known. For fresh, unambiguous intake with no prior work to reconcile, `task_context` can replace intake `task_show`, `task_decisions`, `flow_status` and the inbound-blocker check from `task_links` when the needed fields are complete. Follow needed pages and field continuations. Keep `artifact_list`; use `task_links` for other links. Skip the separate `task_history` and note/log `timeline` reads only if no earlier events or original evidence are needed; context previews do not replace those records. If evidence is incomplete, use full restoration. An absent flow is not unavailable. Keep the shared scope, activity and revision checks, and verify the claim with `task_show`.
2. **Plan and review (two passes).** Pin the plan, scope, checks (including FULL), limits and rollback. Obtain independent acceptance of that plan before an authorized implementation. Record and independently recheck any revision to the plan.
3. **Implement and check (one pass).** Apply the accepted plan and run the scoped checks. Record the candidate revision, commands, inputs and observed results. Preserve contrary evidence, failures and timeouts. Do not treat an isolated pass as a FULL pass.
4. **Review, clean up and verify (target one pass).** Independently review the assembled candidate. Confirm cleanup, run the mandatory FULL gate on the cleaned candidate, then obtain the independent integrated verdict on that revision. Keep those stages distinct even within one assignment. Combine them only if permitted and no edit, separate assignment or specialist is needed. Record every finding, including nits; correct and independently recheck before acceptance. If checks fail or inputs change, return to the affected stage and rerun the required checks. If evidence is missing or a limit stops work, hand off as incomplete.
5. **Close and confirm.** Verify candidate revision, decisions, descendants, findings, checks and verdicts. Check project-wide blocking findings, including findings filed outside the subtree that affect it. Reconcile and finish all passes; verify idle, close the flow and close the task only when authorized. To verify closure, `task_context` can replace separate `task_show` and `flow_status` reads when it shows the current closed task and flow, final revision and outcome, and no open passes. Confirm the intended task disposition from the matching closure event at the current task revision in `task_history` using the context's `history_cursor`. If the cursor is stale, refresh and reread; if the fields or event are insufficient, verify with `task_show` and `flow_status` and resolve any missing history.

### Round accounting and recovery

- Target four coordinated rounds, not a cap or permission to skip gates. Count one round per coordinator dispatch message, even for parallel assignments; nested work belongs to its parent. Count every additional dispatch, correction, recheck and redispatched retry. Record check attempts within a pass separately, including failures and retries. When measuring overhead, count each manual ledger read or write, including pages, refusals and retries; report automated calls separately.
- Choose one accounting owner for a round. In manual mode reserve before dispatch. On an eligible root with absent flow, `flow_start_pass` starts the flow, adopts the owner-approved budget and reserves the first pass. On a running flow, `flow_pass_advance` finishes the open pass and reserves a fresh `next_key` on the same task when the next assignment is ready. Supply current `if_flow_revision`, `if_budget_revision` and `if_task_revision`, plus a stable `request_key` for the exact write. A refused advance does not finish the source; refresh before proceeding. Finish the last pass separately with `flow_pass_finish`; also finish separately when there is no authorized next pass. Respect the owner cap and deadline. An opt-in campaign link in `--passes` mode owns accounting for its linked dispatches; do not combine it with manual ownership of those rounds.
- Before sending a write, retain its exact intent, request and pass keys. On interruption, restore the checkpoint, task and flow revisions, waits, budget, open passes and history before continuing. Reconcile receipts and what actually dispatched. For a lost reply use only the identical keyed request for replay; a receipt is not proof of dispatch. Do not dispatch again when acceptance is uncertain. On a definite conflict refresh state before any changed request. If reconciliation is incomplete, stop dispatch and hand off the unresolved state.

## Research

1. Under `Research: Timeout retries` use `task_add {"type":"sub_task","parent":"APP-S-3","title":"Research: Hypothesis - Reconnect changes retry count"}`. Set `parent` on both `sub_task` children to the returned ID (`APP-S-8` here).
2. Record tests. If interrupted, `task_update {"status":"paused","reason":"Fixture offline","next":"Disable reconnect and repeat"}`. Resume from evidence. Resolve children first, then test the parent claim independently.
3. Use `task_update` with `status:"closed"` and an evidence-based `reason`. Set `disposition:"completed"` for verified hypotheses and `disposition:"rejected"` for refuted ones. Keep uncertain hypotheses open. Report limits. No production edits.
4. Check `parent`, `status` and `disposition` via `task_list {"task":"APP-S-8","view":"all"}`. Conceptual tree with display labels

```text
[Closed] Research: Hypothesis - Reconnect changes retry count
├─ [Rejected] Research: Hypothesis - Delay alone adds an attempt
└─ [Closed] Research: Hypothesis - Immediate reconnect adds an attempt
```

Delay alone yielded three attempts at both 1 s and 5 s. Immediate reconnect yielded four versus three without reconnect. A separate trial at 1 s verified the parent claim with four attempts after reconnect versus three without.

## Design

1. Compare alternatives against requirements and research. Record tradeoffs, failure cases and recommendation.
2. Resolve owner choices via `ori-decisions`. Record selected interfaces and invariants, e.g. `task_note {"text":"Share one attempt counter across reconnects"}`.
3. Verify coverage and tests. Hand off resolved design revision. No implementation.

## Plan

1. Confirm scope and design. Assign `planned` work under its open owning task or milestone, never a closing planning child. Order by dependencies. Set `acceptance` (“Three attempts after reconnect”).
2. Link blocker to dependent via `task_link {"task":"APP-S-3","relation":"block","targets":["APP-P-4"]}`. Inspect edge direction before `task_unlink`. Other relations are `duplicate` and `relate`.
3. Verify coverage and order. Return IDs and first ready item. Close planning only.

## Implement

1. Confirm authorization, prerequisites and baseline. Reproduce defects first. If unreproduced, stop edits. Save inputs, observations, blocker and next test.
2. Make scoped changes. Repeat reproduction, acceptance and regression checks. Record `task_note {"text":"b92bc74 timeout test passed, 3 attempts, suite 42/42"}`. Pin results.
3. Keep failures open. Group findings by affected behavior. Correct and recheck each group. Return revision. Never self-approve.

## Review

1. Pin revision and scope. Test requirements and inspect diff without editing code.
2. File `task_add {"type":"defect","parent":"APP-P-4","title":"Defect: Client - Fourth attempt on timeout","severity":"high","blocking":true,"finding_status":"Open","evidence":"Expected 3, observed 4","artifact":"trace","artifact_owner":"APP-S-3","artifact_revision":2}`. Set `affected` for another target. Separate nonblocking proposals.
3. Record `task_update {"lens":"correctness","revision_reviewed":"a31bc74","verdict":"fail"}` on non-decision work. Use `fail` for violated requirements, `changes_requested` for required revisions, `blocked` for unavailable checks, `pass` for verified acceptance.
4. Return findings. Recheck corrections at new revision before `task_update {"status":"closed","finding_status":"Closed","disposition":"completed"}`. Update reviewed task’s `revision_reviewed` and `verdict`. Root logs leave both unchanged. Report blockers.

## Operations

- **Flows.** Guard transitions with `flow_status` revision and accounting with `budget_revision`. `flow_start` only absent flows. Continue running flows. `flow_pause` with checkpoint and next, `flow_await` for input, `flow_resume` for paused flows or resolved waits. Closed flows are terminal.
- **Passes.** Adopt root budget once via `flow_budget_adopt {"used":0,"cap":4}`. Respect cap and deadline. Reconcile `open_passes` before `flow_pass_reserve {"key":"p1","assignment":"Test retries"}` on running flows. Same task/key for `flow_pass_finish {"key":"p1","outcome":"Three attempts"}`. Guard optional note/next with `if_task_revision`. Then `flow_close {"outcome":"Verified"}`.
- **Files.** `artifact_add {"name":"trace","file":"/work/app/trace.txt"}` reads allowed paths outside .ori. Alternatively use `bytes_base64` or `artifact_link` references. Stage via `artifact_upload_begin`, `artifact_upload_chunk`, `artifact_upload_status` and publish via `artifact_upload_finish`. Omit task for project files. `artifact_show {"name":"trace","versions":true}` lists revisions. Decode `artifact_read {"name":"trace","revision":2}` chunks following `next_offset` through `eof`.
- **Edit.** `task_update_bulk {"items":[{"task":"APP-S-3","if_revision":8}],"add_tags":["retry"]}` accepts distinct tasks in one project and top-level `status`. `task_move` takes parent or root. Retain `to_project` ID mapping.
- **Archive.** Before branch deletion or root `task_archive`, finish passes, close flows and check `flow_pass_assert_idle`. Use `archive_disposition` completed only with all descendants closed, otherwise authorized cancelled or superseded. Verify archive immediately. After `task_reopen` verify restored status.
- **Retire.** `artifact_remove {"name":"trace","if_revision":2}` and rename via `artifact_update {"items":[{"task":"APP-S-3","name":"trace","new_name":"log","if_revision":2}]}` preserve history. Find via `artifact_list {"retired":true}`.
- **Delete permanently only with authorization.** `task_delete` uses bulk task items (`recursive:true` for parents). `artifact_delete` uses rename items without new_name. `keep_current:true` prunes only older unpinned revisions of current names. Otherwise delete entire history. Both default to execution. Preview `dry_run:true` without key or snapshot. Verify counts. Apply unchanged items and modes with `dry_run:false`, returned `snapshot` and fresh `request_key`. Repeat preview after conflict. Report `cleanup_pending:true` as committed with disk cleanup pending.
