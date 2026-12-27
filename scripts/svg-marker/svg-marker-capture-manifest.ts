import { z } from "zod";
import { type parseMarkerInventory } from "./svg-marker-fixture";

export const WIDTH = 300;
const MAX_HEIGHT = 300;
export const INVENTORY_RELATIVE =
  "tests/svg-engine-fixtures/browser-corrections/marker/capture-cases.json";
export const FIXTURE_RELATIVE = "tests/svg-engine-fixtures/upstream/resvg/tests";
const sha = z.string().regex(/^[a-f0-9]{64}$/);
const byte = z.number().int().min(0).max(255);
const rgba = z.tuple([byte, byte, byte, byte]);
const relativeSvg = z.string().regex(/^tests\/painting\/(?:context|marker|overflow)\/[^/]+\.svg$/);
export const diagnosticPixel = z.strictObject({
  x: z
    .number()
    .int()
    .min(0)
    .max(WIDTH - 1),
  y: z
    .number()
    .int()
    .min(0)
    .max(MAX_HEIGHT - 1),
  actual: rgba,
  expected: rgba,
});
const capture = z.strictObject({
  input: relativeSvg,
  inputSha256: sha,
  upstreamPngSha256: sha,
  requestedWidth: z.literal(WIDTH),
  requestedHeight: z.number().int().positive().max(MAX_HEIGHT),
  png: z.strictObject({ path: z.string(), sha256: sha }),
  resources: z.array(z.strictObject({ path: z.string(), sha256: sha })),
  font: z.strictObject({ path: z.string(), sha256: sha }),
});
const captureManifestSchema = z.strictObject({
  schema: z.literal("krr-svg-marker-browser-capture-v1"),
  diagnosticOnly: z.literal(true),
  requestedWidth: z.literal(WIDTH),
  inventorySha256: sha,
  browserVersion: z.string().min(1),
  tool: z.strictObject({ executable: z.string().min(1), sha256: sha }),
  captures: z.array(capture).length(48),
});
export type MarkerInventory = ReturnType<typeof parseMarkerInventory>;
export type MarkerInput = MarkerInventory["cases"][number];
export type CaptureManifest = z.infer<typeof captureManifestSchema>;
export type NativePixel = z.infer<typeof diagnosticPixel>;

export function parseCaptureManifest(
  value: unknown,
  inventory: MarkerInventory,
  inventorySha256: string,
): CaptureManifest {
  let manifest: CaptureManifest;
  try {
    manifest = captureManifestSchema.parse(value);
  } catch {
    throw new Error("capture manifest schema is invalid");
  }
  if (manifest.inventorySha256 !== inventorySha256) {
    throw new Error("capture manifest does not match the fixed inventory");
  }
  if (manifest.captures.length !== inventory.cases.length) {
    throw new Error("capture set is incomplete");
  }
  manifest.captures.forEach((entry, index) => {
    const expected = inventory.cases[index];
    if (
      !expected ||
      entry.input !== expected.input ||
      entry.inputSha256 !== expected.inputSha256 ||
      entry.upstreamPngSha256 !== expected.upstreamPngSha256 ||
      entry.requestedWidth !== expected.requestedWidth ||
      entry.requestedHeight !== expected.requestedHeight ||
      entry.png.path !== `${String(index).padStart(2, "0")}.png`
    ) {
      throw new Error("capture entry differs from its inventory pin");
    }
  });
  return manifest;
}
