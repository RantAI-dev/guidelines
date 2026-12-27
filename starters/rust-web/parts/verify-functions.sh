verify_flows() { ls verify/*.spec.ts 2>/dev/null; }
verify_run()   { web/node_modules/.bin/playwright test --config verify/playwright.config.ts "$@"; }
