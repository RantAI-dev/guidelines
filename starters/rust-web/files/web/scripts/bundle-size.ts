// What a browser downloads before the first screen shows, after compression. Run after the build.
import { join } from "node:path";
import { gzipSync } from "bun";

const LIMIT_KB = 150;
const dist = join(import.meta.dir, "../dist");
const html = await Bun.file(join(dist, "index.html")).text();
const files = [...html.matchAll(/(?:src|href)="\/(assets\/[^"]+\.(?:js|css))"/g)].map(
  (one) => one[1],
);
let bytes = 0;
for (const file of files) bytes += gzipSync(await Bun.file(join(dist, file ?? "")).bytes()).length;
const size = Math.round(bytes / 1024);
if (files.length === 0 || size > LIMIT_KB) {
  console.error(
    `bundle: ${size} kB of ${LIMIT_KB} kB in ${files.length} files. Load a heavy screen or library only when it is opened: const Chart = lazy(() => import("./Chart")).`,
  );
  process.exit(1);
}
console.log(`bundle: ok (${size} kB of ${LIMIT_KB} kB)`);
