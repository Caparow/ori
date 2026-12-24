// Behaviour shared by the project tree and the workspace task groups. A scope names its rows, the controls that
// reach them and the operations that change the ledger; the scenarios run unchanged in both.
import assert from "node:assert/strict";
import { FLOW_STATES, RESOLVE_COLOUR_SOURCE } from "./design.mjs";

const js = JSON.stringify;
const KEYS = Object.freeze({
  ArrowLeft: ["ArrowLeft", 37], " ": ["Space", 32], Enter: ["Enter", 13], Escape: ["Escape", 27], Tab: ["Tab", 9],
  j: ["KeyJ", 74], k: ["KeyK", 75],
});
const SHIFT = 8;

export async function press(session, name, modifiers = 0) {
  const [code, keyCode] = KEYS[name];
  const text = name === "Enter" ? "\r" : name.length === 1 ? name : undefined;
  await session.cdp("Input.dispatchKeyEvent", { type: "keyDown", key: name, code, windowsVirtualKeyCode: keyCode, modifiers, text });
  await session.cdp("Input.dispatchKeyEvent", { type: "keyUp", key: name, code, windowsVirtualKeyCode: keyCode, modifiers });
}

/**
 * Every flow state reaches the screen with the colour of its --dot-<state> token. scope.rows selects the loaded
 * rows; every state must occur among them.
 */
export async function dotColours(scope) {
  const found = await scope.evaluate(`(()=>{
    ${RESOLVE_COLOUR_SOURCE}
    const result={states:{},expected:{}};
    for(const state of ${js(FLOW_STATES)}) result.expected[state]=resolveColour("var(--dot-"+state+")");
    for(const dot of document.querySelectorAll(${js(scope.rows)}+' .flow-dot')){
      const style=getComputedStyle(dot);
      result.states[dot.dataset.state]??=[];
      result.states[dot.dataset.state].push({colour:style.color,alpha:style.backgroundColor,border:style.borderTopWidth});
    }
    return result;
  })()`);
  for (const state of FLOW_STATES) {
    assert(found.states[state]?.length, "A " + state + " dot is present in " + scope.rows);
    for (const dot of found.states[state]) {
      assert.equal(dot.colour, found.expected[state], state + " dot colour");
      if (state === "waiting") assert(dot.alpha === "rgba(0, 0, 0, 0)" && dot.border === "2px", "The waiting dot is a ring");
    }
  }
}

/** j and k move like the arrows inside one tree: one dispatch, one tab stop, and Tab in lands on the row j reached. */
export async function rovingStop(scope, first, second) {
  const first_ = scope.row(first), second_ = scope.row(second);
  await scope.evaluate(`document.querySelector(${js(first_)}).focus({preventScroll:true})`);
  await press(scope.session, "j");
  await scope.wait(() => scope.evaluate(`document.activeElement===document.querySelector(${js(second_)})`), "j moves to the next row");
  const stops = () => scope.evaluate(`[...document.querySelector(${js(second_)}).closest('[role=tree]').querySelectorAll('[role=treeitem]')]
    .filter((e)=>e.getAttribute('tabindex')==='0').map((e)=>e.dataset.taskId)`);
  assert.deepEqual(await stops(), [second], "j leaves one tab stop on the row it reached");
  assert.equal(await scope.evaluate(`document.querySelector(${js(second_)}).getAttribute('aria-selected')`), "true", "j selects");
  await press(scope.session, "Tab", SHIFT);
  assert.equal(await scope.evaluate(`Boolean(document.activeElement.closest('[role=tree]'))`), false, "Shift+Tab leaves the tree");
  await press(scope.session, "Tab");
  assert.equal(await scope.evaluate(`document.activeElement===document.querySelector(${js(second_)})`), true, "Tab returns to the row j reached");
  await press(scope.session, "k");
  await scope.wait(() => scope.evaluate(`document.activeElement===document.querySelector(${js(first_)})`), "k moves to the previous row");
  assert.deepEqual(await scope.evaluate(`[...document.querySelector(${js(first_)}).closest('[role=tree]').querySelectorAll('[role=treeitem]')]
    .filter((e)=>e.getAttribute('tabindex')==='0').map((e)=>e.dataset.taskId)`), [first]);
}

/** Enter opens the task from its row; closing the dialog returns focus to that row. */
export async function returnsToRow(scope, id) {
  const row = scope.row(id);
  await scope.evaluate(`document.querySelector(${js(row)}).focus({preventScroll:true})`);
  await press(scope.session, "Enter");
  await scope.wait(() => scope.evaluate(`Boolean(document.querySelector('dialog#modal[open] [data-dialog=task]'))`), "The task dialog opens");
  await press(scope.session, "Escape");
  await scope.wait(() => scope.evaluate("!document.querySelector('dialog#modal').open"), "The task dialog closes");
  await scope.wait(() => scope.evaluate(`document.activeElement===document.querySelector(${js(row)})`), "Focus returns to the opening row");
}

/**
 * A branch collapsed under a text query stays collapsed through a live refresh, Load more and, for the arrow
 * key, the same again; editing the query reopens it. scope supplies setText, write(), loadMore(), click(), exists(), the two branches
 * with a child of each, and the original and edited text.
 */
export async function queryCollapse(scope) {
  const { branch, child, other, otherChild } = scope;
  const hidden = (id) => scope.evaluate(`(()=>{const e=document.querySelector(${js(scope.row(id))});return e!==null&&e.closest('[hidden]')!==null})()`);
  const stored = () => scope.evaluate(`JSON.parse(sessionStorage.getItem('ori.portal')??'{}')['tree.expanded']??null`);
  const storedBefore = await stored();
  const refreshed = async (action) => {
    await scope.evaluate(`window.queryCollapseMark=document.querySelector(${js(scope.rows)}).closest('[role=group]')`);
    await action();
    await scope.wait(() => scope.evaluate("!window.queryCollapseMark.isConnected"), "A refresh replaces the rows");
  };
  await scope.setText(scope.text);
  await scope.wait(async () => !(await hidden(child)) && await scope.exists(scope.row(child)), "The match is visible under the query");
  await scope.click(scope.row(branch) + " button.disc");
  await scope.wait(() => hidden(child), "A click collapses the branch under a query");
  await scope.evaluate(`document.querySelector(${js(scope.row(other))}).focus({preventScroll:true})`);
  await press(scope.session, "ArrowLeft");
  await scope.wait(() => hidden(otherChild), "ArrowLeft collapses a branch under a query");
  await refreshed(scope.write);
  assert(await hidden(child) && await hidden(otherChild), "Both collapses survive a live refresh");
  await refreshed(scope.loadMore);
  assert(await hidden(child) && await hidden(otherChild), "Both collapses survive Load more");
  assert.deepEqual(await stored(), storedBefore, "A collapse under a query is not stored");
  await scope.setText(scope.editedText);
  await scope.wait(async () => !(await hidden(child)) && !(await hidden(otherChild)), "Editing the query reopens the branches");
}
