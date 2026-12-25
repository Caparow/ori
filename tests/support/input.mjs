// Keyboard and mouse input through the DevTools protocol. A key names its `key` value; its physical code and
// windowsVirtualKeyCode (which drives the browser's default actions: Tab moves focus, Enter and Space activate) come from KEYS.
import assert from "node:assert/strict";

const letter = (name) => [name, { code: "Key" + name.toUpperCase(), keyCode: name.toUpperCase().charCodeAt(0) }];

const KEYS = Object.freeze(Object.fromEntries([
  ["Enter", { code: "Enter", keyCode: 13 }], ["Escape", { code: "Escape", keyCode: 27 }], ["Tab", { code: "Tab", keyCode: 9 }],
  [" ", { code: "Space", keyCode: 32 }], ["/", { code: "Slash", keyCode: 191 }],
  ["ArrowLeft", { code: "ArrowLeft", keyCode: 37 }], ["ArrowUp", { code: "ArrowUp", keyCode: 38 }],
  ["ArrowRight", { code: "ArrowRight", keyCode: 39 }], ["ArrowDown", { code: "ArrowDown", keyCode: 40 }],
  ["Home", { code: "Home", keyCode: 36 }], ["End", { code: "End", keyCode: 35 }],
  ["PageUp", { code: "PageUp", keyCode: 33 }], ["PageDown", { code: "PageDown", keyCode: 34 }],
  ...["a", "j", "k", "l", "n", "R", "s", "u", "x"].map(letter),
]));

/** Press and release the named key. Enter types a carriage return; a single-character key types itself. */
export async function pressKey(cdp, name, modifiers) {
  assert(Object.hasOwn(KEYS, name), "Unknown key " + JSON.stringify(name));
  const { code, keyCode } = KEYS[name];
  const text = name === "Enter" ? "\r" : name.length === 1 ? name : undefined;
  await cdp("Input.dispatchKeyEvent", { type: "keyDown", key: name, code, windowsVirtualKeyCode: keyCode, modifiers, text });
  await cdp("Input.dispatchKeyEvent", { type: "keyUp", key: name, code, windowsVirtualKeyCode: keyCode, modifiers });
}

/** Press and release the left mouse button at a viewport point. */
export async function mouseClick(cdp, point) {
  for (const type of ["mousePressed", "mouseReleased"]) {
    await cdp("Input.dispatchMouseEvent", { type, ...point, button: "left", clickCount: 1 });
  }
}
