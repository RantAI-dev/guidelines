// The Playwright configuration for flows. scripts/verify.sh runs it, and what each flow saw is kept
// as evidence: a trace, a recording and a capture per step. Copy to verify/playwright.config.ts;
// flows are verify/*.spec.ts. In scripts/verify.sh:
//   SURFACE="web"
//   verify_flows() { ls verify/*.spec.ts 2>/dev/null; }
//   verify_run()   { bunx playwright test --config verify/playwright.config.ts "$@"; }
import { defineConfig } from "@playwright/test";

const evidence = `../${process.env.EVIDENCE_DIR ?? ".evidence"}`;
const baseURL = process.env.VERIFY_BASE_URL ?? "http://127.0.0.1:3000";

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
    // TODO(fill): the command that builds and serves this checkout.
    command: "bun run dev",
    url: baseURL,
    // Never reuse a server that is already running: a recording of an old build is not evidence.
    reuseExistingServer: false,
    timeout: 60_000,
  },
});
