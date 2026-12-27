import {
  type CaptureManifest,
  type MarkerInventory,
  type NativePixel,
} from "./svg-marker-capture-manifest";
import { type Rgba } from "./svg-marker-image";
import { type NativeFailureArtifact } from "./svg-marker-native-artifact";

export interface SvgMarkerBrowserDiagnosticOptions {
  repoRoot: string;
  nativeStderrPath: string;
  captureManifestPath: string;
  nativeFailureRoot?: string;
}

export interface DiagnosticSample extends NativePixel {
  browser: Rgba;
  actualMatchesBrowser: boolean;
  expectedMatchesBrowser: boolean;
  nativeFailureArtifact?: Rgba;
  actualMatchesNativeFailureArtifact?: boolean;
}

export interface DiagnosticCase {
  input: string;
  requestedWidth: number;
  requestedHeight: number;
  category: "context" | "marker" | "overflow";
  inputSha256: string;
  upstreamPngSha256: string;
  browserPngSha256: string;
  nativeFailurePngObservedSha256?: string;
  nativeFailureMetadataDifferentPixels?: number;
  nativeFailureVsReferenceDifferingPixels?: number;
  nativeFailureVsBrowserDifferingPixels?: number;
  nativeFailureMatchedLoggedSamples?: number;
  nativeFailureMismatchedLoggedSamples?: number;
  nativeLoggedSampleCount: number;
  nativeBrowserMatchedSamples: number;
  nativeBrowserMismatchedSamples: number;
  browserUpstreamDifferingPixels: number;
  samples: DiagnosticSample[];
}

export interface DiagnosticInputs {
  fixtureRoot: string;
  inventory: MarkerInventory;
  categoryCounts: Record<string, number>;
  manifest: CaptureManifest;
  nativeByInput: Map<string, NativePixel[]>;
  nativeFailureArtifacts: Map<string, NativeFailureArtifact> | undefined;
  captureRoot: string;
}

export interface CaseImages {
  upstream: Uint8Array;
  browser: Uint8Array;
}

export interface NativeFailureComparison {
  vsReference: number;
  vsBrowser: number;
}

export interface DiagnosticTotals {
  nativeFailureVsReferencePixels: number;
  nativeFailureVsBrowserPixels: number;
  nativeFailureMatchedLoggedSamples: number;
  nativeFailureMismatchedLoggedSamples: number;
}
