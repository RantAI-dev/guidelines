// The shape of the web app. Each message says how to fix what it found.
import { dirname, join, relative } from "node:path";
import { Glob } from "bun";
import ts from "typescript";

// A folder may import from itself and from the folders before it.
const ORDER = ["contracts", "lib", "ui", "testing", "features", "app"];
const FILES = ["index.ts", "queries.ts"];
const src = join(import.meta.dir, "../src");
const problems: string[] = [];
const functions = new Map<string, string[]>();
const features = new Map<string, string[]>();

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
  if (/\bfetch\(/.test(text) && path !== "contracts/client.ts") {
    say("calls fetch. Use read(api.GET(…)) in the feature's queries.ts.");
  }
  if (area === "features") {
    if (/\bapi\.[A-Z]+\(/.test(text) && rest.join("/") !== "queries.ts") {
      say("calls the API. Put the call in a hook in queries.ts and use the hook here.");
    }
    const bare = text.match(/<(button|input|select|textarea|table)[\s>]/)?.[1];
    if (bare !== undefined)
      say(`uses a bare <${bare}>. Use the part from ../../ui, and add one there if it is missing.`);
    if (/\buseEffect\(/.test(text)) {
      say(
        "uses useEffect. Load data with usePages or useQuery in queries.ts, compute the rest while rendering, and act in the event handler.",
      );
    }
  }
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
