// The shape of the web app. Each message says how to fix what it found.
import { dirname, join, relative } from "node:path";
import { Glob } from "bun";
import ts from "typescript";

// A folder may import from itself and from the folders before it.
const ORDER = ["contracts", "lib", "ui", "testing", "features", "app"];
const FILES = ["index.ts", "queries.ts"];
type Finding = { line: number; rule: string; message: string };
const src = join(import.meta.dir, "../src");
const problems: string[] = [];
const functions = new Map<string, string[]>();
const features = new Map<string, string[]>();

/** The lines that use an effect hook, also under another name: `React.useEffect`, `useEffect as run`. */
function effects(path: string, text: string): number[] {
  const file = ts.createSourceFile(path, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const lines = new Set<number>();
  const visit = (node: ts.Node) => {
    const isPlainImport = ts.isImportSpecifier(node) && node.propertyName === undefined;
    if (ts.isIdentifier(node) && /^use(Layout|Insertion)?Effect$/.test(node.text)) {
      lines.add(file.getLineAndCharacterOfPosition(node.getStart()).line + 1);
    }
    if (!isPlainImport) ts.forEachChild(node, visit);
  };
  visit(file);
  return [...lines];
}

/**
 * Reports what has no exception. An exception is a comment `shape-allow <rule>: <why>` that covers the
 * two lines under it; guard-diff.sh sends a pull request that adds one to the owner.
 */
function judge(path: string, text: string, found: Finding[]) {
  const allowed = text.split("\n").flatMap((line, index) => {
    const rule = line.match(/(?:\/\/|\/\*) shape-allow ([\w-]+): .{10}/)?.[1];
    return rule === undefined ? [] : [{ line: index + 1, rule }];
  });
  const covers = (one: { line: number; rule: string }, finding: Finding) =>
    one.rule === finding.rule && finding.line >= one.line && finding.line <= one.line + 2;
  for (const finding of found) {
    if (!allowed.some((one) => covers(one, finding)))
      problems.push(`src/${path}:${finding.line} ${finding.message} [${finding.rule}]`);
  }
  for (const one of allowed) {
    if (!found.some((finding) => covers(one, finding))) {
      problems.push(
        `src/${path}:${one.line} allows \`${one.rule}\` and nothing under it needs that. Delete the exception.`,
      );
    }
  }
}

for (const path of [...new Glob("**/*.{ts,tsx}").scanSync(src)].sort()) {
  if (path.endsWith(".gen.ts")) continue;
  const text = await Bun.file(join(src, path)).text();
  const [area = "", feature = "", ...rest] = path.split("/");
  const isTest = /\.test\.tsx?$/.test(path) || area === "testing";
  const say = (message: string) => problems.push(`src/${path}: ${message}`);
  if (area === "features")
    features.set(feature, [...(features.get(feature) ?? []), rest.join("/")]);

  for (const { fileName } of ts.preProcessFile(text).importedFiles) {
    if (!fileName.startsWith(".")) continue;
    const [toArea = "", toFeature = "", ...toRest] = relative(
      src,
      join(src, dirname(path), fileName),
    ).split("/");
    if (toArea === "testing" && !isTest) say("imports testing/ outside a test.");
    else if (ORDER.indexOf(toArea) > ORDER.indexOf(area)) {
      say(
        `imports ${fileName}. ${area}/ comes before ${toArea}/ (${ORDER.join(" < ")}). Move the shared part down, or pass it in as a prop.`,
      );
    }
    if (area === "features" && toArea === area && toFeature !== feature && toRest.length > 0) {
      say(
        `reaches into the feature ${toFeature}. Import from "../${toFeature}", and export there what others may use.`,
      );
    }
  }

  if (isTest) continue;
  const found: Finding[] = [];
  const find = (pattern: RegExp, rule: string, message: string) => {
    for (const [index, line] of text.split("\n").entries()) {
      if (pattern.test(line)) found.push({ line: index + 1, rule, message });
    }
  };
  if (path !== "contracts/client.ts") {
    find(/\bfetch\(/, "fetch", "calls fetch. Use read(api.GET(…)) in the feature's queries.ts.");
  }
  if (area === "features") {
    if (rest.join("/") !== "queries.ts") {
      find(
        /\bapi\.[A-Z]+\(/,
        "api-call",
        "calls the API. Put the call in a hook in queries.ts and use the hook here.",
      );
    }
    find(
      /<(button|input|select|textarea|table)([\s>]|$)/,
      "bare-element",
      "uses a bare element. Use the part from ../../ui, and add one there if it is missing.",
    );
    for (const line of effects(path, text)) {
      const message =
        "uses an effect (useEffect). Load data with usePages or useQuery in queries.ts, compute the rest while rendering, and act in the event handler.";
      found.push({ line, rule: "effect", message });
    }
  }
  judge(path, text, found);
  for (const [, name = ""] of text.matchAll(/^(?:export )?(?:async )?function (\w+)/gm)) {
    functions.set(name, [...(functions.get(name) ?? []), path]);
  }
}

for (const [name, paths] of functions) {
  if (paths.length > 1) {
    problems.push(
      `function ${name} is in ${paths.map((p) => `src/${p}`).join(" and ")}. Keep one, in lib/ or ui/, and import it.`,
    );
  }
}
for (const [feature, files] of features) {
  for (const file of FILES) {
    if (!files.includes(file))
      problems.push(`src/features/${feature}/${file} is missing. Copy the one of projects.`);
  }
  if (!files.some((file) => file.endsWith(".test.tsx"))) {
    problems.push(`src/features/${feature} has no .test.tsx. Copy the one of projects.`);
  }
}

if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log("boundaries: ok");
