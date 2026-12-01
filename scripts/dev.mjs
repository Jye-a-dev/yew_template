import { spawn, spawnSync } from "node:child_process";
import { loadEnv, ROOT_DIR, TAILWIND_BIN, TAILWIND_INPUT, TAILWIND_OUTPUT } from "./env.mjs";

const { env, port } = loadEnv();

console.log(`[dev] Compiling Tailwind CSS v4...`);
const initialCss = spawnSync(
  process.execPath,
  [TAILWIND_BIN, "-i", TAILWIND_INPUT, "-o", TAILWIND_OUTPUT],
  {
    cwd: ROOT_DIR,
    env,
    stdio: "inherit",
  }
);

if (initialCss.status !== 0) {
  process.exit(initialCss.status ?? 1);
}

console.log(`[dev] Starting Tailwind CSS watcher and Trunk dev server on http://localhost:${port}`);

const tailwindWatcher = spawn(
  process.execPath,
  [TAILWIND_BIN, "-i", TAILWIND_INPUT, "-o", TAILWIND_OUTPUT, "--watch"],
  {
    cwd: ROOT_DIR,
    env,
    stdio: "inherit",
  }
);

const trunkServer = spawn("trunk", ["serve", "--address", "0.0.0.0", "--port", String(port)], {
  cwd: ROOT_DIR,
  env,
  stdio: "inherit",
});

let shuttingDown = false;

function shutdown(exitCode = 0) {
  if (shuttingDown) return;
  shuttingDown = true;

  if (!tailwindWatcher.killed) {
    tailwindWatcher.kill("SIGTERM");
  }
  if (!trunkServer.killed) {
    trunkServer.kill("SIGTERM");
  }
  process.exit(exitCode);
}

process.on("SIGINT", () => shutdown(0));
process.on("SIGTERM", () => shutdown(0));

trunkServer.on("exit", (code) => {
  shutdown(code ?? 0);
});

tailwindWatcher.on("exit", (code) => {
  if (!shuttingDown && code && code !== 0) {
    console.error(`[dev] Tailwind watcher exited with code ${code}`);
    shutdown(code);
  }
});
