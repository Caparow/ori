// Let node:test's LCOV reporter merge ranges from real browser and worker processes.
const test = require("node:test");
const fs = require("node:fs");
const path = require("node:path");

test("report recorded Ori JavaScript coverage", { skip: !process.env.ORI_V8_INPUT }, () => {
  const input = process.env.ORI_V8_INPUT;
  for (const file of fs.readdirSync(input)) {
    fs.copyFileSync(path.join(input, file), path.join(process.env.NODE_V8_COVERAGE, file));
  }
});
