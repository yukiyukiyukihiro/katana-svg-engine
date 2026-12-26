import { readFileSync } from "node:fs";
import path from "node:path";
import { sharedDomBundleFragments } from "./bundle/shared-dom-fragments";

const root = path.resolve(import.meta.dir, "..");
const inputs = new Map(
  sharedDomBundleFragments(root).map((group) => [
    path.basename(group.sourcePath),
    [group, ...(group.parts ?? [])],
  ] as const),
);

export function readDomSource(name: string): string {
  const files = inputs.get(name);
  if (!files) throw new Error(`Unknown DOM fixture: ${name}`);
  return files.map(({ sourcePath }) => readFileSync(path.join(root, sourcePath), "utf8")).join("\n");
}
