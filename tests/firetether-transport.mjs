// bun tests/firetether-transport.mjs http://127.0.0.1:PORT /absolute/path/to/FireTether
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { connect } from "node:net";

import { ProjectService, StatusService } from "../api/index.ts";

const [endpoint, checkout] = process.argv.slice(2);
const url = new URL(endpoint);
assert.equal(url.hostname, "127.0.0.1");
assert.equal(url.protocol, "http:");
const packages = resolve(checkout, "packages");
const api = resolve(packages, "tether-api");
const { BaboonHttpClient } = await import(resolve(api, "baboon/transport/http/BaboonHttpClient.ts"));
const { BaboonWebSocketClient } = await import(resolve(api, "baboon/transport/ws/BaboonWebSocketClient.ts"));
const { JsonMuxerCtx, UebaMuxerCtx } = await import(resolve(api, "generated/BaboonSharedRuntime.ts"));
const { TetherRequestContext } = await import(resolve(api, "baboon/TetherRequestContext.ts"));
const { ConsoleLogger, LogLevel } = await import(resolve(packages, "tether-logger/index.ts"));

// Exercise the daemon's admission middleware with explicit wire headers.
for (const request of [
  "POST /api/StatusService/getVersionInfo HTTP/1.1\r\nContent-Type: application/json\r\nContent-Length: 2",
  "GET /api/ws HTTP/1.1\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Version: 13\r\n" +
    "Sec-WebSocket-Key: dGhlIHNhbXBsZSBub25jZQ==",
]) {
  for (const headers of ["Host: other.example", "Host: " + url.host + "\r\nOrigin: https://other.example"]) {
    const socket = connect(Number(url.port), url.hostname);
    try {
      const timeout = setTimeout(() => socket.destroy(new Error("No HTTP status line")), 5000);
      socket.once("close", () => clearTimeout(timeout));
      socket.write(request + "\r\n" + headers + "\r\n\r\n" + (request.startsWith("POST") ? "{}" : ""));
      let response = "";
      for await (const bytes of socket) {
        response += bytes.toString("ascii");
        if (response.includes("\r\n")) break;
      }
      assert.match(response, /^HTTP\/1\.1 403 [^\r\n]*\r\n/);
    } finally {
      socket.destroy();
    }
  }
}

const logger = new ConsoleLogger({ level: LogLevel.Error });
const ctx = TetherRequestContext.anonymous();
const http = new BaboonHttpClient(url.origin, logger);
const ws = await BaboonWebSocketClient.create(logger, "ws://" + url.host + "/api/ws",
  new UebaMuxerCtx(), new JsonMuxerCtx());
try {
  for (const peer of [http, ws]) {
    const ueba = peer.transportUeba.bind(peer, ctx);
    const json = peer.transportJson.bind(peer, ctx);
    const status = new StatusService.StatusServiceClient(ueba, json);
    const projects = new ProjectService.ProjectServiceClient(ueba, json);
    const [version, binaryVersion, streams, binaryStreams] = await Promise.all([
      status.getVersionInfoJson(new StatusService.methods.getversioninfo.In()), status.getVersionInfo(new StatusService.methods.getversioninfo.In()),
      status.streamsJson(new StatusService.methods.streams.In()), status.streams(new StatusService.methods.streams.In()),
    ]);
    for (const info of [version, binaryVersion]) {
      assert.equal(info.current, "1.0.0");
      assert.equal(info.minimum, info.current);
    }
    for (const routes of [streams, binaryStreams]) {
      assert.equal(routes.events, "/admin/api/events");
      assert.equal(routes.upload, "/admin/api/artifacts/upload");
      assert.equal(routes.download, "/admin/api/artifacts/download");
    }
    const list = new ProjectService.methods.projectlist.In();
    const first = await projects.projectListJson(list);
    assert.deepEqual((await projects.projectList(list)).projects, first.projects);
    const unknown = encoding => ({ message: peer === http
      ? "HttpClient " + encoding + " NoService/unknown failed: 404 Not Found Unknown service"
      : "Unknown service" });
    await assert.rejects(peer.transportJson(ctx, "NoService", "unknown", "{}"), unknown("JSON"));
    await assert.rejects(peer.transportUeba(ctx, "NoService", "unknown", new Uint8Array()), unknown("UEBA"));
    assert.equal((await status.getVersionInfoJson(new StatusService.methods.getversioninfo.In())).current, "1.0.0");
  }
} finally {
  ws.close();
}
console.log("FireTether HTTP and WebSocket clients verified with generated Ori JSON and UEBA calls.");
