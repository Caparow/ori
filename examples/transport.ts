import { BaboonBinReader, BaboonBinWriter, BinTools, decodeFailure, Failure } from "@ori/api";

const timeout = () => AbortSignal.timeout(15_000);

export class Refusal extends Error {
  readonly failure: Failure;
  readonly status: number | undefined;

  constructor(failure: Failure, status: number | undefined) {
    super(failure.message);
    this.failure = failure;
    this.status = status;
  }
}

function reject(message: string, status: number | undefined): never {
  let failure: Failure;
  try {
    failure = decodeFailure(message);
  } catch {
    throw new Error(message);
  }
  throw new Refusal(failure, status);
}

async function post(origin: string, service: string, method: string, data: string | Uint8Array) {
  const type = typeof data === "string" ? "application/json" : "application/octet-stream";
  const response = await fetch(origin + "/api/" + service + "/" + method, {
    method: "POST",
    headers: { "Content-Type": type },
    body: typeof data === "string" ? data : data.slice(),
    signal: timeout(),
    redirect: "error",
  });
  if (!response.ok) {
    const message = await response.text();
    if (response.headers.get("content-type") !== "application/json") throw new Error(message);
    reject(message, response.status);
  }
  if (response.headers.get("content-type") !== type) throw new Error("Unexpected response format");
  return response;
}

async function exchange(socket: WebSocket, frame: string | Uint8Array<ArrayBuffer>) {
  if (socket.onmessage) throw new Error("This example allows one outstanding request per socket");
  const signal = timeout();
  try {
    return await new Promise<string | ArrayBuffer>((resolve, fail) => {
      signal.onabort = () => fail(signal.reason);
      socket.onerror = socket.onclose = () => fail(new Error("WebSocket connection lost"));
      socket.onmessage = event => resolve(event.data);
      if (socket.readyState === WebSocket.OPEN) socket.send(frame);
      else if (socket.readyState === WebSocket.CONNECTING) socket.onopen = () => socket.send(frame);
      else fail(new Error("WebSocket closed"));
    });
  } catch (error) {
    socket.close();
    throw error;
  } finally {
    signal.onabort = socket.onopen = socket.onerror = socket.onclose = socket.onmessage = null;
  }
}

export function connection(origin: string, protocol: "http" | "ws") {
  const ws = protocol === "ws" ? new WebSocket(origin.replace("http:", "ws:") + "/api/ws") : null;
  if (ws) ws.binaryType = "arraybuffer";

  async function json(serviceName: string, methodName: string, payload: string) {
    if (!ws) return (await post(origin, serviceName, methodName, payload)).text();
    const messageId = crypto.randomUUID();
    const response = await exchange(ws, JSON.stringify({ kind: 0, messageId, serviceName, methodName, payload }));
    if (typeof response !== "string") throw new Error("Expected a text frame");
    const reply = JSON.parse(response);
    if (reply.messageId !== messageId) throw new Error("Unexpected message ID");
    if (reply.kind === 2) reject(reply.message, undefined);
    if (reply.kind !== 1 || reply.serviceName !== serviceName || reply.methodName !== methodName ||
        typeof reply.payload !== "string") throw new Error("Unexpected reply");
    return reply.payload as string;
  }

  async function ueba(serviceName: string, methodName: string, payload: Uint8Array) {
    if (!ws) return new Uint8Array(await (await post(origin, serviceName, methodName, payload)).arrayBuffer());
    const messageId = crypto.randomUUID();
    const writer = new BaboonBinWriter();
    BinTools.writeByte(writer, 0);
    BinTools.writeUuid(writer, messageId);
    BinTools.writeString(writer, serviceName);
    BinTools.writeString(writer, methodName);
    BinTools.writeBytes(writer, payload);
    const bytes = await exchange(ws, writer.toBytes().slice());
    if (typeof bytes === "string") throw new Error("Expected a binary frame");
    const reader = new BaboonBinReader(new Uint8Array(bytes));
    const kind = BinTools.readByte(reader);
    if (BinTools.readUuid(reader) !== messageId) throw new Error("Unexpected message ID");
    if (kind === 2) {
      const message = BinTools.readString(reader);
      if (reader.remaining()) throw new Error("Trailing bytes");
      reject(message, undefined);
    }
    if (kind !== 1 || BinTools.readString(reader) !== serviceName ||
        BinTools.readString(reader) !== methodName) throw new Error("Unexpected reply");
    const data = BinTools.readBytes(reader);
    if (reader.remaining()) throw new Error("Trailing bytes");
    return data;
  }
  return { protocol, ueba, json, close() { if (ws) ws.close(); } };
}
