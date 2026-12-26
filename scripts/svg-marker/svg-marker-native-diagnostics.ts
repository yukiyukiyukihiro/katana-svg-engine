import path from "node:path";
import {
  FIXTURE_RELATIVE,
  type MarkerInput,
  type NativePixel,
  diagnosticPixel,
} from "./svg-marker-capture-manifest";
import { pixelsDiffer } from "./svg-marker-image";

export interface NativeDiagnosticCase {
  input: string;
  samples: NativePixel[];
}

export function parseNativeDiagnostics(
  text: string,
  crateRoot: string,
  allowedInputs: readonly MarkerInput[],
): NativeDiagnosticCase[] {
  const allowed = new Map(allowedInputs.map((entry) => [entry.input, entry]));
  if (allowed.size !== 48) throw new Error("invalid marker input set");
  const groups: NativeDiagnosticCase[] = [];
  let pending: NativePixel[] = [];
  for (const line of text.split(/\r?\n/u)) {
    appendNativePixel(line, pending);
    const inputPath = nativeAssertionPath(line);
    if (inputPath === undefined) continue;
    groups.push(finishNativeCase(inputPath, pending, crateRoot, allowed, groups));
    pending = [];
  }
  requireCompleteNativeInventory(pending, groups, allowed.size);
  return groups;
}

function appendNativePixel(line: string, pending: NativePixel[]): void {
  if (!line.includes("pixel (") || !line.includes("differs:")) return;
  pending.push(parsePixelLine(line));
  if (pending.length > 8) throw new Error("too many logged native pixels");
}

function nativeAssertionPath(line: string): string | undefined {
  return line.match(/assertion `left == right` failed: upstream fixture (.+)$/u)?.[1];
}

function finishNativeCase(
  inputPath: string,
  samples: NativePixel[],
  crateRoot: string,
  allowed: ReadonlyMap<string, MarkerInput>,
  existing: readonly NativeDiagnosticCase[],
): NativeDiagnosticCase {
  if (samples.length === 0) throw new Error("native fixture has no logged pixels");
  const input = normalizeFixturePath(inputPath, crateRoot);
  const dimensions = allowed.get(input);
  if (!dimensions || existing.some((entry) => entry.input === input)) {
    throw new Error("native fixture path is unknown or duplicated");
  }
  validateNativeSamples(samples, dimensions.requestedWidth, dimensions.requestedHeight);
  return { input, samples };
}

function validateNativeSamples(
  samples: readonly NativePixel[],
  width: number,
  height: number,
): void {
  const positions = samples.map(({ x, y }) => `${x},${y}`);
  const hasDuplicatePosition = new Set(positions).size !== samples.length;
  const hasMatchingPixel = samples.some(({ actual, expected }) => !pixelsDiffer(actual, expected));
  const hasOutOfBoundsPixel = samples.some(({ x, y }) => x >= width || y >= height);
  if (hasDuplicatePosition || hasMatchingPixel || hasOutOfBoundsPixel) {
    throw new Error("native pixel diagnostics are duplicated, matching, or outside case bounds");
  }
}

function requireCompleteNativeInventory(
  pending: readonly NativePixel[],
  groups: readonly NativeDiagnosticCase[],
  expectedCount: number,
): void {
  if (pending.length !== 0 || groups.length !== expectedCount) {
    throw new Error("native diagnostics do not cover the fixed marker inventory");
  }
}

function parsePixelLine(line: string): NativePixel {
  const match = line.match(
    /pixel \((\d+),(\d+)\) differs: actual=Some\(\[(\d+), (\d+), (\d+), (\d+)\]\) expected=Some\(\[(\d+), (\d+), (\d+), (\d+)\]\)/u,
  );
  if (!match) throw new Error("native pixel diagnostic is malformed or incomplete");
  const values = match.slice(1).map(Number);
  try {
    return diagnosticPixel.parse({
      x: values[0],
      y: values[1],
      actual: values.slice(2, 6),
      expected: values.slice(6, 10),
    });
  } catch {
    throw new Error("native pixel diagnostic is outside the supported RGBA8 bounds");
  }
}

function normalizeFixturePath(value: string, crateRoot: string): string {
  if (!value || value.includes("\\") || value.includes("\0")) {
    throw new Error("native fixture path is invalid");
  }
  const fixtureRoot = path.resolve(crateRoot, FIXTURE_RELATIVE);
  const resolved = path.isAbsolute(value) ? path.resolve(value) : path.resolve(crateRoot, value);
  const relative = path.relative(fixtureRoot, resolved);
  if (relative.startsWith(`..${path.sep}`) || path.isAbsolute(relative) || relative === "..") {
    throw new Error("native fixture path escapes the upstream fixture root");
  }
  return relative.split(path.sep).join("/");
}
