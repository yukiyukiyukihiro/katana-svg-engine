import { expect, test } from "bun:test";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { markerInventoryFixture } from "./svg-marker-inventory-test-fixture";
import { inspectNativeFailureArtifacts } from "./svg-marker-native-artifact";
import { artifactMutations, type Fixture } from "./svg-marker-native-artifact-cases";

function withFixture(run: (fixture: Fixture) => void): void {
  const root = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), "krr-native-svg-artifact-")));
  try {
    const repoRoot = path.join(root, "repo");
    const crateRoot = repoRoot;
    const fixtureRoot = path.join(repoRoot, "tests/svg-engine-fixtures/upstream/resvg/tests");
    const artifactRoot = path.join(root, "artifacts");
    fs.mkdirSync(crateRoot, { recursive: true });
    fs.mkdirSync(artifactRoot, { recursive: true });
    const inventory = markerInventoryFixture();
    const artifactDirectories = inventory.cases.map((entry, index) => {
      const input = path.join(fixtureRoot, entry.input);
      const reference = path.join(fixtureRoot, entry.input.replace(/\.svg$/u, ".png"));
      fs.mkdirSync(path.dirname(input), { recursive: true });
      fs.writeFileSync(input, "fixture svg");
      fs.writeFileSync(reference, "fixture reference png");
      const directory = path.join(
        artifactRoot,
        `svg-render-failure-${String(index).padStart(4, "0")}`,
      );
      fs.mkdirSync(directory);
      fs.writeFileSync(path.join(directory, "actual.png"), "unread placeholder png");
      fs.writeFileSync(
        path.join(directory, "metadata.json"),
        JSON.stringify({
          input: path.relative(crateRoot, input),
          reference: path.relative(crateRoot, reference),
          width: entry.requestedWidth,
          height: entry.requestedHeight,
          differentPixels: 1,
        }),
      );
      return directory;
    });
    run({
      root,
      repoRoot,
      crateRoot,
      fixtureRoot,
      artifactRoot,
      inventory,
      artifactDirectories,
    });
  } finally {
    fs.rmSync(root, { recursive: true, force: true });
  }
}

test("matches all 48 native failure artifacts to inventory input, reference, and dimensions", () => {
  withFixture((fixture) => {
    const artifacts = inspectNativeFailureArtifacts(
      fixture.artifactRoot,
      fixture.repoRoot,
      fixture.inventory,
    );
    expect(artifacts.size).toBe(48);
    expect(artifacts.get("tests/painting/marker/percent-values.svg")).toMatchObject({
      width: 300,
      height: 150,
      differentPixels: 1,
    });
  });
});

test.each(artifactMutations)(
  "rejects invalid native failure artifact inventory: %s",
  (_label, mutate, expectedError) => {
    withFixture((fixture) => {
      const artifactRoot = mutate(fixture);
      expect(() =>
        inspectNativeFailureArtifacts(artifactRoot, fixture.repoRoot, fixture.inventory),
      ).toThrow(expectedError);
    });
  },
);
