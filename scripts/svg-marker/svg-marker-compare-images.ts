import { type MarkerInput, type NativePixel } from "./svg-marker-capture-manifest";
import { category, readCaseImages } from "./svg-marker-diagnostic-inputs";
import {
  type CaseImages,
  type DiagnosticCase,
  type DiagnosticInputs,
  type DiagnosticSample,
  type NativeFailureComparison,
} from "./svg-marker-diagnostic-types";
import { countRgbaDifferences, pixelsDiffer, rgbaAt } from "./svg-marker-image";
import { type NativeFailureArtifact } from "./svg-marker-native-artifact";

function compareNativeFailureImages(
  artifact: NativeFailureArtifact | undefined,
  images: CaseImages,
  width: number,
  height: number,
): NativeFailureComparison | undefined {
  if (!artifact) return undefined;
  const vsReference = countRgbaDifferences(artifact.pixels, images.upstream, width, height);
  if (vsReference !== artifact.differentPixels) {
    throw new Error("native failure PNG difference count differs from artifact metadata");
  }
  return {
    vsReference,
    vsBrowser: countRgbaDifferences(artifact.pixels, images.browser, width, height),
  };
}

function compareLoggedSample(
  sample: NativePixel,
  images: CaseImages,
  width: number,
  nativeFailure: NativeFailureArtifact | undefined,
): DiagnosticSample {
  const browser = rgbaAt(images.browser, sample.x, sample.y, width);
  const upstream = rgbaAt(images.upstream, sample.x, sample.y, width);
  if (pixelsDiffer(sample.expected, upstream)) {
    throw new Error("native expected pixel differs from the pinned upstream PNG");
  }
  const base = {
    ...sample,
    browser,
    actualMatchesBrowser: !pixelsDiffer(sample.actual, browser),
    expectedMatchesBrowser: !pixelsDiffer(sample.expected, browser),
  };
  if (!nativeFailure) return base;
  const nativePixel = rgbaAt(nativeFailure.pixels, sample.x, sample.y, width);
  return {
    ...base,
    nativeFailureArtifact: nativePixel,
    actualMatchesNativeFailureArtifact: !pixelsDiffer(sample.actual, nativePixel),
  };
}

export function buildDiagnosticCase(
  index: number,
  entry: MarkerInput,
  inputs: DiagnosticInputs,
): DiagnosticCase {
  const capture = inputs.manifest.captures[index];
  const nativeSamples = inputs.nativeByInput.get(entry.input);
  if (!capture || !nativeSamples) throw new Error("marker evidence set is incomplete");
  const nativeFailure = inputs.nativeFailureArtifacts?.get(entry.input);
  if (inputs.nativeFailureArtifacts && !nativeFailure) {
    throw new Error("native failure artifact case is missing");
  }
  const { requestedWidth: width, requestedHeight: height } = entry;
  const images = readCaseImages(entry, capture, inputs);
  const nativeFailureComparison = compareNativeFailureImages(nativeFailure, images, width, height);
  const samples = nativeSamples.map((sample) =>
    compareLoggedSample(sample, images, width, nativeFailure),
  );
  const browserUpstreamDifferingPixels = countRgbaDifferences(
    images.browser,
    images.upstream,
    width,
    height,
  );
  const nativeBrowserMatchedSamples = samples.filter(
    (sample) => sample.actualMatchesBrowser,
  ).length;
  const nativeFailureMatchedSamples = samples.filter(
    (sample) => sample.actualMatchesNativeFailureArtifact,
  ).length;
  return {
    input: entry.input,
    category: category(entry.input),
    requestedWidth: width,
    requestedHeight: height,
    inputSha256: entry.inputSha256,
    upstreamPngSha256: entry.upstreamPngSha256,
    browserPngSha256: capture.png.sha256,
    ...(nativeFailure && nativeFailureComparison
      ? {
          nativeFailurePngObservedSha256: nativeFailure.pngSha256,
          nativeFailureMetadataDifferentPixels: nativeFailure.differentPixels,
          nativeFailureVsReferenceDifferingPixels: nativeFailureComparison.vsReference,
          nativeFailureVsBrowserDifferingPixels: nativeFailureComparison.vsBrowser,
          nativeFailureMatchedLoggedSamples: nativeFailureMatchedSamples,
          nativeFailureMismatchedLoggedSamples: samples.length - nativeFailureMatchedSamples,
        }
      : {}),
    nativeLoggedSampleCount: samples.length,
    nativeBrowserMatchedSamples,
    nativeBrowserMismatchedSamples: samples.length - nativeBrowserMatchedSamples,
    browserUpstreamDifferingPixels,
    samples,
  };
}
