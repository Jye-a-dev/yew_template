import { spawnSync } from "node:child_process";
import { loadEnv, ROOT_DIR, TAILWIND_BIN, TAILWIND_INPUT, TAILWIND_OUTPUT } from "./env.mjs";

const { env } = loadEnv();

console.log("[build] Compiling minified Tailwind CSS v4...");
const cssBuild = spawnSync(
  process.execPath,
  [TAILWIND_BIN, "-i", TAILWIND_INPUT, "-o", TAILWIND_OUTPUT, "--minify"],
  {
    cwd: ROOT_DIR,
    env,
    stdio: "inherit",
  }
);

if (cssBuild.status !== 0) {
  process.exit(cssBuild.status ?? 1);
}

console.log("[build] Building Yew Wasm bundle via Trunk...");
const trunkBuild = spawnSync("trunk", ["build", "--release"], {
  cwd: ROOT_DIR,
  env,
  stdio: "inherit",
});

process.exit(trunkBuild.status ?? 1);
