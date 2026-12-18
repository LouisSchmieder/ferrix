import { spawn } from "node:child_process";
import { once } from "node:events";
import { fileURLToPath } from "node:url";

export const root = fileURLToPath(new URL("..", import.meta.url));
export const origin = "http://127.0.0.1:3074";

export async function startServer() {
  const server = spawn(process.env.SERVER ?? "target/release/islands-diff", { cwd: root, stdio: ["ignore", "pipe", "inherit"] });
  server.lines = "";
  server.stdout.on("data", (data) => (server.lines += data));
  while (!server.lines.includes("listening")) {
    const [reason] = await Promise.race([once(server.stdout, "data"), once(server, "exit")]);
    if (server.exitCode !== null) throw new Error(`server exited: ${reason}`);
  }
  server.stop = async () => {
    const exited = once(server, "exit");
    server.kill();
    await exited;
  };
  return server;
}

export async function get(path) {
  const response = await fetch(origin + path);
  if (!response.ok) throw new Error(`${path}: ${response.status}`);
  return Buffer.from(await response.arrayBuffer());
}

export function median(values) {
  const sorted = values.filter((value) => value != null).sort((a, b) => a - b);
  return sorted.length ? sorted[Math.floor(sorted.length / 2)] : null;
}
