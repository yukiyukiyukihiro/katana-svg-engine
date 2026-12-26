import fs from "node:fs";
import path from "node:path";
import {
  type CaptureManifest,
  FIXTURE_RELATIVE,
  INVENTORY_RELATIVE,
  type MarkerInput,
  type MarkerInventory,
  parseCaptureManifest,
} from "./svg-marker-capture-manifest";
import {
  type CaseImages,
  type DiagnosticInputs,
  type SvgMarkerBrowserDiagnosticOptions,
} from "./svg-marker-diagnostic-types";
import { fixturePath, parseMarkerInventory } from "./svg-marker-fixture";
import { readStableRgbaPng, sha256 } from "./svg-marker-image";
import { readNativeFailureArtifacts } from "./svg-marker-native-artifact";
import { parseNativeDiagnostics } from "./svg-marker-native-diagnostics";

function digest(bytes: Uint8Array): string {
  return sha256(bytes);
}

export function category(input: string): "context" | "marker" | "overflow" {
  const value = input.split("/")[2];
  if (value === "context" || value === "marker" || value === "overflow") return value;
  throw new Error("marker fixture category is invalid");
}

function inventoryCategories(inventory: MarkerInventory): Record<string, number> {
  const counts = { context: 0, marker: 0, overflow: 0 };
  for (const entry of inventory.cases) counts[category(entry.input)] += 1;
  if (counts.context !== 3 || counts.marker !== 44 || counts.overflow !== 1) {
    throw new Error("marker inventory category counts differ");
  }
  return counts;
}

function resolvePinnedCapturePath(captureRoot: string, capturePath: string): string {
  if (!/^\d{2}\.png$/u.test(capturePath)) throw new Error("capture PNG path is invalid");
  const file = path.join(captureRoot, capturePath);
  try {
    if (fs.realpathSync(file) !== file || !fs.statSync(file).isFile()) {
      throw new Error("capture PNG is not canonical");
    }
    return file;
  } catch {
    throw new Error("capture PNG is missing or does not match its pin");
  }
}

function readMarkerInventory(repoRoot: string): { bytes: Uint8Array; value: MarkerInventory } {
  const bytes = fs.readFileSync(path.join(repoRoot, INVENTORY_RELATIVE));
  try {
    return {
      bytes,
      value: parseMarkerInventory(JSON.parse(bytes.toString("utf8")) as unknown),
    };
  } catch {
    throw new Error("marker inventory is invalid");
  }
}

function verifyInventoryFixturePins(fixtureRoot: string, inventory: MarkerInventory): void {
  for (const entry of inventory.cases) {
    const input = fixturePath(fixtureRoot, entry.input);
    const reference = fixturePath(fixtureRoot, entry.input.replace(/\.svg$/u, ".png"));
    if (
      digest(fs.readFileSync(input)) !== entry.inputSha256 ||
      digest(fs.readFileSync(reference)) !== entry.upstreamPngSha256
    ) {
      throw new Error("upstream fixture differs from its inventory pin");
    }
  }
}

function readCanonicalDiagnosticText(file: string): string {
  if (fs.realpathSync(file) !== file || !fs.statSync(file).isFile()) {
    throw new Error("diagnostic inputs must be canonical regular files");
  }
  return fs.readFileSync(file, "utf8");
}

function readCaptureManifest(
  file: string,
  inventory: MarkerInventory,
  inventorySha256: string,
): CaptureManifest {
  const text = readCanonicalDiagnosticText(file);
  try {
    return parseCaptureManifest(JSON.parse(text) as unknown, inventory, inventorySha256);
  } catch {
    throw new Error("capture manifest does not match the marker inventory");
  }
}

export function loadDiagnosticInputs(options: SvgMarkerBrowserDiagnosticOptions): DiagnosticInputs {
  const repoRoot = fs.realpathSync(options.repoRoot);
  const fixtureRoot = fs.realpathSync(path.join(repoRoot, FIXTURE_RELATIVE));
  const { bytes, value: inventory } = readMarkerInventory(repoRoot);
  const inventorySha256 = digest(bytes);
  const captureManifestPath = path.resolve(repoRoot, options.captureManifestPath);
  const nativeStderrPath = path.resolve(repoRoot, options.nativeStderrPath);
  const manifest = readCaptureManifest(captureManifestPath, inventory, inventorySha256);
  const nativeText = readCanonicalDiagnosticText(nativeStderrPath);
  verifyInventoryFixturePins(fixtureRoot, inventory);
  const nativeCases = parseNativeDiagnostics(
    nativeText,
    repoRoot,
    inventory.cases,
  );
  const nativeFailureArtifacts =
    options.nativeFailureRoot === undefined
      ? undefined
      : readNativeFailureArtifacts(
          path.resolve(repoRoot, options.nativeFailureRoot),
          repoRoot,
          inventory,
        );
  return {
    fixtureRoot,
    inventory,
    categoryCounts: inventoryCategories(inventory),
    manifest,
    nativeByInput: new Map(nativeCases.map((entry) => [entry.input, entry.samples])),
    nativeFailureArtifacts,
    captureRoot: fs.realpathSync(path.dirname(captureManifestPath)),
  };
}

export function readCaseImages(
  entry: MarkerInput,
  capture: CaptureManifest["captures"][number],
  inputs: DiagnosticInputs,
): CaseImages {
  const upstreamPath = fixturePath(inputs.fixtureRoot, entry.input.replace(/\.svg$/u, ".png"));
  return {
    upstream: readStableRgbaPng(
      upstreamPath,
      entry.requestedWidth,
      entry.requestedHeight,
      entry.upstreamPngSha256,
    ).pixels,
    browser: readStableRgbaPng(
      resolvePinnedCapturePath(inputs.captureRoot, capture.png.path),
      entry.requestedWidth,
      entry.requestedHeight,
      capture.png.sha256,
    ).pixels,
  };
}
