// Starts a feature as a copy of `projects`, with every name changed and every list updated. What it
// writes compiles and passes its tests; you then change the fields and rules to the ones you need.
//
//   bun scripts/new-feature.ts <plural> <singular>      bun scripts/new-feature.ts price-lists price-list
import { cpSync, existsSync, readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { $ } from "bun";

const root = join(import.meta.dir, "..");
const word = /^[a-z][a-z0-9]*(-[a-z][a-z0-9]*)*$/;
const [plural = "", singular = ""] = process.argv.slice(2);

function stop(message: string): never {
  console.error(`new-feature: ${message}`);
  process.exit(1);
}

if (!word.test(plural) || !word.test(singular) || plural === singular) {
  stop("usage: bun scripts/new-feature.ts <plural> <singular>, in kebab-case: price-lists price-list");
}

const snake = (name: string) => name.replaceAll("-", "_");
const pascal = (name: string) => name.replace(/(^|-)([a-z])/g, (_, __, letter) => letter.toUpperCase());
const camel = (name: string) => name.replace(/-([a-z])/g, (_, letter) => letter.toUpperCase());
const words = (name: string) => name.replaceAll("-", " ");
const sentence = (name: string) => words(name).replace(/^./, (letter) => letter.toUpperCase());

const PROSE = /\b(No|New|Create|Creates|An?|a|an|the|this|This|archived|of|shows)( [a-z]+)? $/;

/** The text of a file of `projects`, about the new feature. `code` is how its language joins words. */
function renamed(text: string, code: (name: string) => string): string {
  return text
    .replaceAll('"/projects"', `"/${plural}"`)
    .replaceAll("/v1/projects", `/v1/${plural}`)
    .replace(/(?<![A-Za-z])Projects(?![A-Za-z])/g, sentence(plural))
    .replaceAll("Projects", pascal(plural))
    .replaceAll("Project", pascal(singular))
    .replace(/project(s?)/g, (_, s: string, at: number, whole: string) => {
      const name = s === "s" ? plural : singular;
      const line = whole.slice(whole.lastIndexOf("\n", at) + 1, at);
      return PROSE.test(line) || /^\s*\/\//.test(line) ? words(name) : code(name);
    });
}

function rename(folder: string, code: (name: string) => string) {
  for (const file of readdirSync(folder)) {
    const path = join(folder, file);
    writeFileSync(path, renamed(readFileSync(path, "utf8"), code));
    const name = file.replace("Projects", pascal(plural)).replace("Project", pascal(singular));
    renameSync(path, join(folder, name.replace("projects.", `${plural}.`)));
  }
}

/** Adds a line above the marker `// new-feature: <name>`. */
function register(file: string, marker: string, line: string) {
  const path = join(root, file);
  const text = readFileSync(path, "utf8");
  const found = text.match(new RegExp(`^( *)// new-feature: ${marker}$`, "m"));
  if (found === null) stop(`${file} has lost its line "// new-feature: ${marker}". Put it back.`);
  writeFileSync(path, text.replace(found[0], `${found[1]}${line}\n${found[0]}`));
}

const rust = `rust/crates/features/src/${snake(plural)}`;
const web = `web/src/features/${plural}`;
const page = `docs/features/${plural}.md`;
for (const path of [rust, web, page]) {
  if (existsSync(join(root, path))) stop(`${path} is already there.`);
}

cpSync(join(root, "rust/crates/features/src/projects"), join(root, rust), { recursive: true });
rename(join(root, rust), snake);
const entry = join(root, rust, "mod.rs");
writeFileSync(entry, readFileSync(entry, "utf8").replace(/^\/\/!.*/, `//! ${sentence(plural)}. What must be true: ${page}`));
register("rust/crates/features/src/lib.rs", "mod", `pub mod ${snake(plural)};`);
register("rust/crates/features/src/lib.rs", "router", `.merge(${snake(plural)}::router())`);

const migrations = join(root, "rust/migrations");
const last = readdirSync(migrations).sort().at(-1) ?? "0000";
const number = String(Number.parseInt(last, 10) + 1).padStart(4, "0");
const migration = `rust/migrations/${number}_${snake(plural)}.sql`;
const table = readFileSync(join(migrations, "0002_projects.sql"), "utf8");
writeFileSync(join(root, migration), renamed(table, snake));

cpSync(join(root, "web/src/features/projects"), join(root, web), { recursive: true });
rename(join(root, web), camel);
register("web/src/app/features.ts", "import", `import { ${camel(plural)} } from "../features/${plural}";`);
register("web/src/app/features.ts", "list", `${camel(plural)},`);

writeFileSync(
  join(root, page),
  `# ${sentence(plural)}

TODO(fill): one sentence. What a user can do here.

- Where: Menu > ${sentence(plural)}
- Shortcut: none
- Spec: none
- Flow: none yet

## Must be true

- TODO(fill): each rule of this feature, as a situation and what must then happen.

## States to capture

- The list with rows, empty, loading and failed. The form with a field error and with a conflict.
`,
);

await $`cd ${join(root, "rust")} && cargo fmt`.quiet();
await $`cd ${join(root, "web")} && bunx biome check --write src/features/${plural} src/app/features.ts`.quiet().nothrow();
await $`${join(root, "scripts/gen-api.sh")}`.quiet();

console.log(`new-feature: ${plural} is a working copy of projects. Make it yours, in this order:
  1. ${migration}      its columns
  2. ${rust}/types.rs      its fields, and the check of each one
  3. ${rust}/tests.rs      one test for each rule, before the code that makes it pass
  4. ${rust}/store.rs, routes.rs      its queries and rules; delete what it does not need
  5. scripts/gen-api.sh      gives the web the new types
  6. ${web}/      its form, its row, its test
  7. ${page}      replace the TODO(fill) lines
  8. scripts/check.sh --changed      until it prints PASS`);
