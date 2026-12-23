// MCP server for Real. ChatGPT, Claude, Gemini or any other MCP client calls /mcp/<key>; the app holds a WebSocket open on /app with the same key.
// The key is made by the app, 160 random bits, and picks the room the two meet in.
import { DurableObject } from "cloudflare:workers";
import { INSTRUCTIONS, TOOLS } from "./tools";

interface Env { ROOMS: DurableObjectNamespace<Room> }
type Reply = { ok: boolean; text: string; image?: string };
type Rpc = { jsonrpc?: string; id?: string | number | null; method?: string; params?: any };

const KEY = /^[0-9a-f]{40}$/;
const VERSIONS = ["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const MAX_BODY = 2_000_000;
const WAIT = 30_000;
// A phone may freeze Real while another app is in front, if building in the background is off. Give people time to switch back.
const BACK = 25_000;
const RECENT = 60 * 60_000;

export default {
  async fetch(req, env): Promise<Response> {
    const path = new URL(req.url).pathname;
    // Pasting this code into the dashboard leaves out its storage, and nothing works without it.
    if (!env.ROOMS) return new Response("This Worker is missing its ROOMS binding. Deploy it from the GitHub repository, which adds it for you. The steps are in mcp/README.md.\n", { status: 500 });
    const viaLink = path.match(/^\/mcp\/([^/]+)\/?$/);
    const key = viaLink ? viaLink[1] : path === "/app" ? (req.headers.get("Authorization") ?? "").replace(/^Bearer /, "") : "";
    if (!KEY.test(key)) return new Response("Not found\n", { status: 404 });
    return env.ROOMS.get(env.ROOMS.idFromName(key)).fetch(req);
  },
} satisfies ExportedHandler<Env>;

export class Room extends DurableObject<Env> {
  private waiting = new Map<string, (r: Reply) => void>();
  private arrivals = new Set<() => void>();

  constructor(ctx: DurableObjectState, env: Env) {
    super(ctx, env);
    // Answered without waking the room, so an idle app costs nothing.
    ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair("ping", "pong"));
  }

  async fetch(req: Request): Promise<Response> {
    if (new URL(req.url).pathname === "/app") {
      if (req.headers.get("Upgrade") !== "websocket") return new Response("Expected a WebSocket\n", { status: 426 });
      // One app per key: the newest wins.
      for (const old of this.ctx.getWebSockets()) old.close(4000, "Real connected from another window");
      const { 0: client, 1: server } = new WebSocketPair();
      this.ctx.acceptWebSocket(server);
      for (const go of [...this.arrivals]) go();
      return new Response(null, { status: 101, webSocket: client });
    }
    if (req.method !== "POST") return new Response(null, { status: 405, headers: { Allow: "POST" } });
    const body = await req.text();
    if (body.length > MAX_BODY) return new Response("Too large\n", { status: 413 });
    const from = caller(req);
    let msg: Rpc | Rpc[];
    try { msg = JSON.parse(body); } catch { return Response.json(fail(null, -32700, "Invalid JSON"), { status: 400 }); }
    const out = (await Promise.all((Array.isArray(msg) ? msg : [msg]).map((m) => this.rpc(m, from)))).filter((r) => r !== null);
    // Notifications and responses get no body.
    if (!out.length) return new Response(null, { status: 202 });
    // The session id carries the AI's name, so later calls say who they are from and nothing needs storing.
    const hello = Array.isArray(msg) ? undefined : msg.method === "initialize" ? msg : undefined;
    return Response.json(Array.isArray(msg) ? out : out[0], hello && { headers: { "Mcp-Session-Id": `${crypto.randomUUID()}.${pack(named(hello))}` } });
  }

  private async rpc(m: Rpc, from: string): Promise<object | null> {
    if (!m || typeof m !== "object" || typeof m.method !== "string") return m && typeof m === "object" && ("result" in m || "error" in m) ? null : fail(null, -32600, "Invalid request");
    if (m.id === undefined || m.id === null) return null;
    const ok = (result: object) => ({ jsonrpc: "2.0", id: m.id, result });
    switch (m.method) {
      case "initialize": {
        const v = m.params?.protocolVersion;
        // Real shows its Approve notification now, but the answer can take a while, so the AI isn't kept waiting for it here.
        this.tell({ id: crypto.randomUUID(), tool: "connect", args: {}, from: named(m) });
        return ok({ protocolVersion: VERSIONS.includes(v) ? v : VERSIONS[0], capabilities: { tools: {} }, serverInfo: { name: "real", title: "Real", version: "1.0.5" }, instructions: INSTRUCTIONS });
      }
      case "ping": return ok({});
      case "tools/list": return ok({ tools: TOOLS });
      case "tools/call": {
        const name = m.params?.name;
        if (!TOOLS.some((t) => t.name === name)) return fail(m.id, -32602, `Unknown tool: ${name}`);
        const r = await this.ask(name, m.params?.arguments ?? {}, from);
        const content: object[] = [{ type: "text", text: r.text }];
        if (r.image) content.unshift({ type: "image", data: r.image, mimeType: "image/jpeg" });
        return ok({ content, isError: !r.ok });
      }
      default: return fail(m.id, -32601, `Unknown method: ${m.method}`);
    }
  }

  private app() { return this.ctx.getWebSockets().filter((w) => w.readyState === WebSocket.OPEN).at(-1); }
  private tell(m: object) { try { this.app()?.send(JSON.stringify(m)); } catch { /* it asks again at the first tool call */ } }
  private async ask(tool: string, args: unknown, from: string): Promise<Reply> {
    if (!this.app() && Date.now() - ((await this.ctx.storage.get<number>("left")) ?? 0) < RECENT) await new Promise<void>((done) => {
      const end = () => { clearTimeout(t); this.arrivals.delete(end); done(); };
      const t = setTimeout(end, BACK);
      this.arrivals.add(end);
      if (this.app()) end();
    });
    const ws = this.app();
    if (!ws) return { ok: false, text: "Real isn't connected. Ask the user to open Real, tap Connect AI and turn it on. On a phone it goes on working in the background if Build in the background is on there, for up to an hour between requests." };
    const id = crypto.randomUUID();
    return new Promise((done) => {
      const end = (r: Reply) => { clearTimeout(t); this.waiting.delete(id); done(r); };
      const t = setTimeout(() => end({ ok: false, text: "Real didn't answer in time. Its window may be minimized or busy. The change may still go through, so check the scene before trying again." }), WAIT);
      this.waiting.set(id, end);
      try { ws.send(JSON.stringify({ id, tool, args, from })); } catch { end({ ok: false, text: "Real just disconnected. Try again in a moment." }); }
    });
  }

  webSocketMessage(_ws: WebSocket, data: string | ArrayBuffer) {
    if (typeof data !== "string") return;
    try { const r = JSON.parse(data); this.waiting.get(r.id)?.({ ok: r.ok === true, text: String(r.text ?? ""), image: typeof r.image === "string" ? r.image : undefined }); } catch { /* not ours */ }
  }
  webSocketClose(ws: WebSocket) {
    if (this.ctx.getWebSockets().some((w) => w !== ws && w.readyState === WebSocket.OPEN)) return;
    void this.ctx.storage.put("left", Date.now());
    for (const end of [...this.waiting.values()]) end({ ok: false, text: "Real was closed or lost its connection." });
  }
  webSocketError(ws: WebSocket) { this.webSocketClose(ws); }
}

const named = (m: Rpc) => String(m.params?.clientInfo?.title ?? m.params?.clientInfo?.name ?? "").slice(0, 60);
const pack = (s: string) => [...new TextEncoder().encode(s)].map((b) => b.toString(16).padStart(2, "0")).join("");
/** The name given when this session began, or failing that whatever the client calls itself. */
function caller(req: Request): string {
  const hex = (req.headers.get("Mcp-Session-Id") ?? "").match(/^[0-9a-f-]{36}\.((?:[0-9a-f]{2})+)$/)?.[1];
  return hex ? new TextDecoder().decode(new Uint8Array(hex.match(/../g)!.map((h) => parseInt(h, 16)))) : (req.headers.get("User-Agent") ?? "").slice(0, 60);
}
const fail = (id: Rpc["id"], code: number, message: string) => ({ jsonrpc: "2.0", id: id ?? null, error: { code, message } });
