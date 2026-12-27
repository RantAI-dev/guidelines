/TODO(fill): install only the toolchains/,/if: matrix.part == 'rust'/d
/part does not pay for another's setup/d
/TODO(fill): install what the product needs/,/bunx playwright install/d
s|^\(      \)- uses: oven-sh/setup-bun@v2|\1- uses: oven-sh/setup-bun@v2\n\1- uses: dtolnay/rust-toolchain@stable\n\1  with: { components: "clippy, rustfmt" }\n\1- uses: Swatinem/rust-cache@v2\n\1  with: { workspaces: rust }|
s|^\(      \)- run: scripts/verify.sh|\1- run: web/node_modules/.bin/playwright install --with-deps chromium\n\1- run: scripts/verify.sh|
