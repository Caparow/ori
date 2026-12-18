---
name: ori-decisions
description: Ask and resolve owner questions through decision tasks, ordered options and attributed answers.
---

# Ori decisions

1. Call `recap` with `project`, `task` and `descendants:true` for the owner's latest answers and notes. Read the relevant task, notes, history and supporting artifacts using `task_show`, `task_history` and `artifact_list`. Check `task_decisions` for an existing answer.
2. Create a decision with `task_add`, `type:"decision"`, the question as its title and the affected task as `parent`. Attribute every supported write to the actor. A question, option, note or reason that the owner supplied is recorded with `author:{"kind":"owner"}`, in the owner's words. An answer the owner gave is recorded as the owner's. Identify the asking agent with `author:{"kind":"agent","agent":"reviewer","session":"s3"}`. Use ordered, nonblank `options` with the recommendation first. Omit options for a written response. Ask the owner and continue independent work.
3. List open questions with `task_decisions` and `state:"open"`. Supply `task` for a subtree. Add `direct:true` to include only that task if it is a decision and its immediate decision children. `direct:true` requires `task`. Pass each non-null `next_cursor` as `cursor` with the same scope and filters. Hand off the project directory and the decision's public ID.
4. Record an explicit answer with `task_answer`. Supply `project`, the decision's `task`, `answer`, the author, and the current `if_revision`. Use a one-based integer for an option, including when two labels match. A string records literal text. Include the owner's stated reason when available. For example, an owner's second choice uses `"answer":2` and `"author":{"kind":"owner"}`.
5. Answering closes the decision. Re-read it after a conflict. Edit an open question with `task_update` and its current `if_revision`. Omit options to keep them. Use `options:[]` or CLI `--clear-options` to request a written answer. Revisit an answer using `task_reopen`, its current revision and a reason. Previous answers remain accessible through `task_history`.
