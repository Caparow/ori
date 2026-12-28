// Keep raw JSON intact until the daemon sees it, including deliberately invalid keys.
import { registerHooks } from "node:module";
import { createInterface } from "node:readline";
import { BaboonCodecContext, Failure } from "../../api/browser.mjs";
import { binding } from "./baboon.mjs";

const api = new URL("../../api/browser.mjs", import.meta.url).href;
registerHooks({
  resolve(name, context, next) {
    return name === "@ori/api" ? { url: api, shortCircuit: true } : next(name, context);
  },
});
const { connection, Refusal } = await import("../../examples/transport.ts");
const ctx = BaboonCodecContext.Default;
const [origin, protocol, format] = process.argv.slice(2);
const peer = connection(origin, protocol);
try {
  for await (const line of createInterface({ input: process.stdin })) {
    const { method, input } = JSON.parse(line);
    const { service, In, Out, Client } = binding(method);
    try {
      if (format === "json") {
        const output = await peer.json(service, method, JSON.stringify(input));
        console.log(JSON.stringify({ result: JSON.parse(output) }));
      } else {
        const client = new Client(peer.ueba, peer.json);
        const output = await client[method](In.jsonCodec().decode(ctx, input));
        console.log(JSON.stringify({ result: Out.jsonCodec().encode(ctx, output) }));
      }
    } catch (error) {
      if (!(error instanceof Refusal)) throw error;
      console.log(JSON.stringify({ status: error.status, error: Failure.jsonCodec().encode(ctx, error.failure) }));
    }
  }
} finally {
  peer.close();
}
