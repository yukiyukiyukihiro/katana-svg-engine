import { WIDTH } from "./svg-marker-capture-manifest";
import {
  type DiagnosticCase,
  type DiagnosticInputs,
  type DiagnosticTotals,
} from "./svg-marker-diagnostic-types";

export function createCategorySummary(): Record<
  "context" | "marker" | "overflow",
  {
    cases: number;
    browserUpstreamDifferingPixels: number;
    nativeSamples: number;
    nativeBrowserMatches: number;
  }
> {
  const row = () => ({
    cases: 0,
    browserUpstreamDifferingPixels: 0,
    nativeSamples: 0,
    nativeBrowserMatches: 0,
  });
  return { context: row(), marker: row(), overflow: row() };
}

export function addCaseToSummary(
  summary: ReturnType<typeof createCategorySummary>,
  entry: DiagnosticCase,
): void {
  const row = summary[entry.category];
  row.cases += 1;
  row.browserUpstreamDifferingPixels += entry.browserUpstreamDifferingPixels;
  row.nativeSamples += entry.nativeLoggedSampleCount;
  row.nativeBrowserMatches += entry.nativeBrowserMatchedSamples;
}

export function addNativeFailureTotals(totals: DiagnosticTotals, entry: DiagnosticCase): void {
  totals.nativeFailureVsReferencePixels += entry.nativeFailureVsReferenceDifferingPixels ?? 0;
  totals.nativeFailureVsBrowserPixels += entry.nativeFailureVsBrowserDifferingPixels ?? 0;
  totals.nativeFailureMatchedLoggedSamples += entry.nativeFailureMatchedLoggedSamples ?? 0;
  totals.nativeFailureMismatchedLoggedSamples += entry.nativeFailureMismatchedLoggedSamples ?? 0;
}

export function createDiagnosticReport(
  inputs: DiagnosticInputs,
  cases: DiagnosticCase[],
  categorySummary: ReturnType<typeof createCategorySummary>,
  totals: DiagnosticTotals,
): Record<string, unknown> {
  const nativeLoggedSampleCount = cases.reduce(
    (count, entry) => count + entry.nativeLoggedSampleCount,
    0,
  );
  const nativeBrowserMatchedSamples = cases.reduce(
    (count, entry) => count + entry.nativeBrowserMatchedSamples,
    0,
  );
  const browserUpstreamDifferingPixels = cases.reduce(
    (count, entry) => count + entry.browserUpstreamDifferingPixels,
    0,
  );
  return {
    schema: "krr-svg-marker-browser-diagnostic-v1",
    diagnosticOnly: true,
    fullNativePngComparison: inputs.nativeFailureArtifacts !== undefined,
    fullBrowserPngComparison: true,
    coverage: "logged-first-eight-differing-pixels-only",
    requestedWidth: WIDTH,
    caseCount: cases.length,
    categoryCounts: inputs.categoryCounts,
    nativeLoggedSamples: {
      compared: nativeLoggedSampleCount,
      matchingBrowser: nativeBrowserMatchedSamples,
      differingFromBrowser: nativeLoggedSampleCount - nativeBrowserMatchedSamples,
      casesWithAllSamplesMatchingBrowser: cases.filter(
        (entry) => entry.nativeBrowserMatchedSamples === entry.nativeLoggedSampleCount,
      ).length,
    },
    browserComparedWithUpstream: {
      scope: "full-image-rgba8",
      differingPixels: browserUpstreamDifferingPixels,
    },
    ...(inputs.nativeFailureArtifacts
      ? {
          nativeFailurePngComparison: {
            scope: "full-image-rgba8",
            caseCount: inputs.nativeFailureArtifacts.size,
            comparedWithUpstreamDifferingPixels: totals.nativeFailureVsReferencePixels,
            comparedWithBrowserDifferingPixels: totals.nativeFailureVsBrowserPixels,
            loggedSamplesCompared:
              totals.nativeFailureMatchedLoggedSamples +
              totals.nativeFailureMismatchedLoggedSamples,
            loggedSamplesMatching: totals.nativeFailureMatchedLoggedSamples,
            loggedSamplesDiffering: totals.nativeFailureMismatchedLoggedSamples,
            loggedStderrSamplesRemainLimited: true,
          },
        }
      : {}),
    categorySummary,
    cases,
  };
}
