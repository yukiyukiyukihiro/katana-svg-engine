import { readDomSource } from "./dom-source-test-adapter";
import { createContext, runInContext } from "node:vm";

type Box = { x: number; y: number; width: number; height: number };
type NodeInput = {
  attributes?: Record<string, string>;
  box?: Box;
  children?: TestNode[];
  textContent?: string;
};
type TestNode = {
  attributes: Record<string, string>;
  children: TestNode[];
  className: string;
  getAttribute: (name: string) => string | null;
  getBBox: () => Box;
  id: string;
  localName: string;
  parentNode: TestNode | null;
  style: { getPropertyPriority: () => string; getPropertyValue: (name: string) => string };
  textContent: string;
  _textContent: string;
};

export function node(localName: string, input: NodeInput = {}): TestNode {
  const attributes = input.attributes ?? {};
  const children = input.children ?? [];
  const result: TestNode = {
    attributes,
    children,
    className: attributes.class ?? "",
    getAttribute: (name) => attributes[name] ?? null,
    getBBox: () => input.box ?? { x: 0, y: 0, width: 0, height: 0 },
    id: attributes.id ?? "",
    localName,
    parentNode: null,
    style: {
      getPropertyPriority: () => "",
      getPropertyValue: (name) => attributes[`style:${name}`] ?? "",
    },
    textContent: input.textContent ?? "",
    _textContent: input.textContent ?? "",
  };
  for (const child of children) child.parentNode = result;
  return result;
}

function createMeasurementContext(source: TestNode, target: TestNode) {
  const context = createContext({
    KatanaNode: class {},
    katanaAnchoredTextNodeBox: (_node: TestNode, text: string, x: number, y: number) => ({
      x,
      y,
      width: text.length,
      height: 1,
    }),
    document: { documentElement: source },
    source,
    target,
  });
  for (const name of [
    "dom_css_style.js",
    "svg_transform_bounds.js",
    "dom_layout.js",
    "dom_measure.js",
  ]) {
    runInContext(readDomSource(name), context);
  }
  return context;
}

function runMeasurement(source: TestNode, target: TestNode, expression: string) {
  return runInContext(expression, createMeasurementContext(source, target));
}

function boxValues(box: Box) {
  return {
    x: box.x,
    y: box.y,
    width: box.width,
    height: box.height,
  };
}

export function measure(source: TestNode, target: TestNode) {
  const result = runMeasurement(
    source,
    target,
    "({ childBoxes: katanaVisibleChildBoxes(target), measured: katanaVisibleMeasuredBoxAccurate(target) })",
  ) as { childBoxes: Box[]; measured: Box };
  return {
    childBoxes: result.childBoxes.map(boxValues),
    measured: boxValues(result.measured),
  };
}

export function measureAccurate(source: TestNode, target: TestNode) {
  return boxValues(runMeasurement(source, target, "katanaMeasuredBoxAccurate(target)") as Box);
}
