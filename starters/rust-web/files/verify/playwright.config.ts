// scripts/verify.sh runs this. Each flow leaves a trace, a recording and its captures as evidence.
import { createHash } from "node:crypto";
import { defineConfig } from "@playwright/test";

const evidence = `../${process.env.EVIDENCE_DIR ?? ".evidence"}`;
// Ports of this checkout's own, so that two checkouts can be verified at once.
const port = 20_000 + (Number.parseInt(createHash("sha256").update(process.cwd()).digest("hex").slice(0, 6), 16) % 10_000);
const baseURL = `http://127.0.0.1:${port}`;

export default defineConfig({
  testDir: ".",
  outputDir: `${evidence}/flows`,
  reporter: [["list"], ["html", { outputFolder: `${evidence}/report`, open: "never" }]],
  forbidOnly: true,
  // A flow that needs a second try is a flow nobody can trust. Wait for the thing instead.
  retries: 0,
  workers: 1,
  use: { baseURL, trace: "on", video: "on", screenshot: "on" },
  webServer: {
    command: "./serve.sh",
    env: { WEB_PORT: String(port), LISTEN: `127.0.0.1:${port + 10_000}` },
    url: baseURL,
    // Never reuse a server that is already running: a recording of an old build is not evidence.
    reuseExistingServer: false,
    timeout: 300_000,
  },
});
