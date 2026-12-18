import { randomUUID } from "node:crypto";
import { writeFile } from "node:fs/promises";
import { join } from "node:path";

/** Snapshot before navigation destroys the page's coverage counters. */
export async function browserCoverage(cdp, scripts) {
  const directory = process.env.ORI_BROWSER_COVERAGE;
  if (!directory) return async () => {};
  await cdp("Debugger.enable");
  await cdp("Profiler.enable");
  await cdp("Profiler.startPreciseCoverage", { callCount: true, detailed: true });
  return async () => {
    const { result } = await cdp("Profiler.takePreciseCoverage");
    const rows = result.filter(({ url }) => url.startsWith("http://127.0.0.1:"));
    for (const row of rows) {
      // Unload handlers can report counters after their execution context has gone away.
      const script = scripts.get(row.scriptId);
      if (script?.url !== row.url || !/^[a-f0-9]{64}$/.test(script.hash)) {
        throw new Error("Missing parsed script identity for " + row.url + " (" + row.scriptId + ")");
      }
      row.sourceHash = script.hash;
    }
    if (rows.length) {
      await writeFile(join(directory, randomUUID() + ".json"), JSON.stringify({ result: rows }));
    }
  };
}
