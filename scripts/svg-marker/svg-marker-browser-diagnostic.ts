import fs from "node:fs";
import path from "node:path";
import { parseArgs } from "node:util";
import { buildDiagnosticCase } from "./svg-marker-compare-images";
import { loadDiagnosticInputs } from "./svg-marker-diagnostic-inputs";
import {
  addCaseToSummary,
  addNativeFailureTotals,
  createCategorySummary,
  createDiagnosticReport,
} from "./svg-marker-diagnostic-report";
import {
  type DiagnosticCase,
  type DiagnosticTotals,
  type SvgMarkerBrowserDiagnosticOptions,
} from "./svg-marker-diagnostic-types";

export { countRgbaDifferences, pixelsDiffer } from "./svg-marker-image";
export { parseCaptureManifest } from "./svg-marker-capture-manifest";
export { parseNativeDiagnostics, type NativeDiagnosticCase } from "./svg-marker-native-diagnostics";
export type { SvgMarkerBrowserDiagnosticOptions } from "./svg-marker-diagnostic-types";

export function createSvgMarkerBrowserDiagnostic(
  options: SvgMarkerBrowserDiagnosticOptions,
): Record<string, unknown> {
  const inputs = loadDiagnosticInputs(options);
  const cases: DiagnosticCase[] = [];
  const categorySummary = createCategorySummary();
  const totals: DiagnosticTotals = {
    nativeFailureVsReferencePixels: 0,
    nativeFailureVsBrowserPixels: 0,
    nativeFailureMatchedLoggedSamples: 0,
    nativeFailureMismatchedLoggedSamples: 0,
  };
  for (const [index, entry] of inputs.inventory.cases.entries()) {
    const result = buildDiagnosticCase(index, entry, inputs);
    cases.push(result);
    addCaseToSummary(categorySummary, result);
    addNativeFailureTotals(totals, result);
  }
  return createDiagnosticReport(inputs, cases, categorySummary, totals);
}

export function writeDiagnosticExclusive(
  repoRoot: string,
  outputPath: string,
  report: unknown,
): void {
  const tmpRoot = fs.realpathSync(path.join(repoRoot, "tmp"));
  const resolved = path.resolve(repoRoot, outputPath);
  const parent = fs.realpathSync(path.dirname(resolved));
  const relativeParent = path.relative(tmpRoot, parent);
  if (
    !resolved.startsWith(`${tmpRoot}${path.sep}`) ||
    relativeParent.startsWith(`..${path.sep}`) ||
    relativeParent === ".." ||
    path.isAbsolute(relativeParent)
  ) {
    throw new Error("diagnostic output must be under tmp");
  }
  try {
    fs.writeFileSync(resolved, `${JSON.stringify(report, null, 2)}\n`, { flag: "wx" });
  } catch {
    throw new Error("diagnostic output already exists or cannot be created");
  }
}

if (import.meta.main) {
  try {
    const args = parseArgs({
      args: process.argv.slice(2),
      options: {
        repo: { type: "string", default: process.cwd() },
        "native-stderr": { type: "string" },
        "capture-manifest": { type: "string" },
        "native-failure-root": { type: "string" },
        output: { type: "string" },
      },
      strict: true,
    });
    const {
      repo,
      "native-stderr": nativeStderrPath,
      "capture-manifest": captureManifestPath,
      "native-failure-root": nativeFailureRoot,
      output,
    } = args.values;
    if (!nativeStderrPath || !captureManifestPath || !output) {
      throw new Error("missing arguments");
    }
    const report = createSvgMarkerBrowserDiagnostic({
      repoRoot: repo,
      nativeStderrPath,
      captureManifestPath,
      ...(nativeFailureRoot === undefined ? {} : { nativeFailureRoot }),
    });
    writeDiagnosticExclusive(fs.realpathSync(repo), output, report);
  } catch {
    console.error("SVG marker browser diagnostic failed");
    process.exitCode = 1;
  }
}
