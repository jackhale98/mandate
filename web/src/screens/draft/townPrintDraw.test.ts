import { describe, expect, it } from "vitest";
import type { TownMap } from "../../hub/townLayout";
import { focusCell } from "./townPrintDraw";

// Only what focusCell reads: buildings (place, kind, front, district, state), districts, start.
const map = {
  start: 1,
  buildings: [
    { place: 7, kind: "town_hall", front: 10, district: 0 },
    { place: 9, kind: "plant", front: 20, district: 1 },
    { place: null, kind: "house", front: 30, district: 1, state: "construction" },
    { place: null, kind: "house", front: 40, district: 2 },
  ],
  districts: [
    { index: 0, id: 100, street: 11 },
    { index: 1, id: 101, street: 21 },
    { index: 2, id: 102, street: 41 },
  ],
} as unknown as TownMap;

describe("the front page's picture", () => {
  it("is of the story's place, at its door", () => {
    expect(focusCell(map, { kind: "place", id: 9 })).toEqual({ cell: 20, pictured: true });
  });
  it("is of a plot being built on in the story's neighbourhood, else its streets", () => {
    expect(focusCell(map, { kind: "hood", id: 101 })).toEqual({ cell: 30, pictured: true });
    expect(focusCell(map, { kind: "hood", id: 102 })).toEqual({ cell: 41, pictured: true });
  });
  it("falls back to the town hall when the story has no spot, or the layout lacks it", () => {
    expect(focusCell(map, null)).toEqual({ cell: 10, pictured: false });
    expect(focusCell(map, { kind: "place", id: 55 })).toEqual({ cell: 10, pictured: false });
    expect(focusCell(map, { kind: "hood", id: 999 })).toEqual({ cell: 10, pictured: false });
  });
});
