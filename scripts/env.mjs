import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

export const ROOT_DIR = path.resolve(__dirname, "..");
export const TAILWIND_INPUT = path.join(ROOT_DIR, "src", "styles", "global.css");
export const TAILWIND_OUTPUT = path.join(ROOT_DIR, "src", "styles", "tailwind.generated.css");
export const TAILWIND_BIN = path.join(
  ROOT_DIR,
  "node_modules",
  "@tailwindcss",
  "cli",
  "dist",
  "index.mjs"
);

/**
 * Parse a .env file into a key/value map without overriding existing process.env values.
 */
export function loadEnv() {
  const envPath = path.join(ROOT_DIR, ".env");
  const fileVars = {};

  if (existsSync(envPath)) {
    const content = readFileSync(envPath, "utf8");
    for (const rawLine of content.split(/\r?\n/)) {
      const line = rawLine.trim();
      if (!line || line.startsWith("#")) continue;
      const eqIndex = line.indexOf("=");
      if (eqIndex === -1) continue;

      const key = line.slice(0, eqIndex).trim();
      let value = line.slice(eqIndex + 1).trim();
      if (
        (value.startsWith('"') && value.endsWith('"')) ||
        (value.startsWith("'") && value.endsWith("'"))
      ) {
        value = value.slice(1, -1);
      }
      if (key) {
        fileVars[key] = value;
      }
    }
  }

  // process.env ALWAYS overrides .env
  const merged = { ...fileVars, ...process.env };
  const rawPort = process.env.PORT || fileVars.PORT || "5000";
  const port = Number.parseInt(rawPort, 10);

  if (Number.isNaN(port) || port <= 0 || port > 65535) {
    throw new Error(`Invalid PORT value: "${rawPort}"`);
  }

  merged.PORT = String(port);
  return { env: merged, port };
}
