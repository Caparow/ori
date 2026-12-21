import assert from "node:assert/strict";
import test from "node:test";
import { DecisionService, TaskService, Author, Answer_Literal } from "ori-api";
import { answer } from "../dist/watches.js";
import { fixture } from "../../tests/fixture.mjs";

test("a parent closed during timeline verification disqualifies an otherwise unchanged decision", async t => {
  const f = await fixture(t);
  const { project, client } = f;
  const owner = new Author("owner", undefined, undefined);
  const { task: root } = await client.tasks.taskAddJson(
    TaskService.methods.taskadd.In.fromPlain({ project, title: "Parent", type: "task", author: owner }),
  );
  const agent = new Author("agent", "pi", "fixture");
  const { task: q } = await client.tasks.taskAddJson(
    TaskService.methods.taskadd.In.fromPlain({ project, parent: root.id, title: "Decision?", type: "decision", author: agent }),
  );
  const { task: answered } = await client.decisions.taskAnswerJson(
    new DecisionService.methods.taskanswer.In(new Answer_Literal("ship"), owner, undefined, project, undefined, undefined, q.id),
  );
  const checked = await answer(
    {
      tasks: client.tasks,
      activity: { timelineJson: async input => {
        const page = await client.activity.timelineJson(input);
        await client.tasks.taskUpdateJson(
          TaskService.methods.taskupdate.In.fromPlain({
            project,
            task: root.id,
            author: owner,
            status: "closed",
            reason: "finished",
            disposition: "completed",
          }),
        );
        return page;
      } },
    },
    { project, id: q.id, agent: "pi", session: "fixture", revision: Number(q.revision) },
  );
  const { task: current } = await client.tasks.taskShowJson(new TaskService.methods.taskshow.In(project, q.id));
  assert.equal(current.revision, answered.revision);
  assert.equal(current.ancestorHistorical, true);
  assert.equal(checked, undefined);
});
