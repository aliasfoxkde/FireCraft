// Lightweight zero-dependency Node.js ESM SDK for FireCraft MCP JSON-RPC 2.0.
import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

export class FireCraftClient {
  constructor(binary = "firecraft", options = {}) {
    this.binary = binary;
    this.cwd = options.cwd;
    this.proc = null;
    this.rl = null;
    this.pending = new Map();
    this.nextId = 1;
  }

  async connect() {
    if (!this.proc) {
      this.proc = spawn(this.binary, ["mcp"], {
        cwd: this.cwd,
        stdio: ["pipe", "pipe", "pipe"],
      });
      this.rl = createInterface({ input: this.proc.stdout });
      this.rl.on("line", (line) => {
        if (!line.trim()) return;
        const msg = JSON.parse(line);
        const entry = this.pending.get(msg.id);
        if (!entry) return;
        this.pending.delete(msg.id);
        if (msg.error) {
          entry.reject(new Error(`MCP ${msg.error.code}: ${msg.error.message}`));
        } else {
          entry.resolve(msg.result ?? {});
        }
      });
    }
    return this.request("initialize", { protocolVersion: "2024-11-05" });
  }

  request(method, params) {
    if (!this.proc) {
      return Promise.reject(new Error("FireCraftClient is not connected"));
    }
    const id = this.nextId++;
    const payload = { jsonrpc: "2.0", id, method };
    if (params !== undefined) payload.params = params;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.proc.stdin.write(JSON.stringify(payload) + "\n");
    });
  }

  callTool(name, argumentsObj = {}) {
    return this.request("tools/call", { name, arguments: argumentsObj });
  }

  apply(command) {
    return this.callTool("apply", { command });
  }

  script(commands) {
    return this.callTool("script", { commands });
  }

  info() {
    return this.callTool("info", {});
  }

  export(output) {
    return this.callTool("export", { output });
  }

  close() {
    if (this.rl) this.rl.close();
    if (this.proc) this.proc.kill();
    this.proc = null;
  }
}
