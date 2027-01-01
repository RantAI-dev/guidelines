/TODO(fill): install only the toolchains/,/if: matrix.part == 'rust'/d
/part does not pay for another's setup/d
/TODO(fill): install what the product needs/,/bunx playwright install/d
s|^\(      \)- uses: oven-sh/setup-bun@.*|&\n\1- uses: dtolnay/rust-toolchain@e3de266d830a87de7ef0d2a8fd0427848d6e58f1 # stable\n\1  with: { toolchain: stable, components: "clippy, rustfmt" }\n\1- uses: Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0 # v2.9.3\n\1  with: { workspaces: rust }|
s|^\(      \)- run: scripts/verify.sh|\1- run: web/node_modules/.bin/playwright install --with-deps chromium\n\1- run: scripts/verify.sh|
