import { describe, expect, it } from "vitest";
import type { TownMap } from "../../hub/townLayout";
import { focusCell, focusPoint } from "./townPrintDraw";

// Only what focusCell and focusPoint read: buildings (place, kind, footprint, front, district, state), districts, props (a sinkhole's), width, start.
const map = {
  width: 10,
  start: 1,
  buildings: [
    { place: 7, kind: "town_hall", x: 0, y: 0, w: 9, h: 5, front: 10, district: 0 },
    // A works 6 wide and 4 deep at (2, 10): its door on the bottom row (13). Its `front` is a stand-in id for focusCell.
    { place: 9, kind: "plant", x: 2, y: 10, w: 6, h: 4, front: 20, district: 1 },
    { place: null, kind: "house", x: 4, y: 3, w: 2, h: 2, front: 30, district: 1, state: "construction" },
    { place: null, kind: "house", x: 6, y: 6, w: 3, h: 2, front: 40, district: 2 },
    // A neighbourhood with a boarded house, land set aside and the player's home.
    { place: null, kind: "house", x: 0, y: 20, w: 2, h: 2, front: 50, district: 3, home: true, state: "reserved" },
    { place: null, kind: "house", x: 3, y: 20, w: 2, h: 2, front: 51, district: 3, state: "boarded" },
    { place: null, kind: "house", x: 6, y: 20, w: 2, h: 2, front: 52, district: 3, state: "reserved" },
  ],
  districts: [
    { index: 0, id: 100, street: 11 },
    { index: 1, id: 101, street: 21 },
    { index: 2, id: 102, street: 41 },
    { index: 3, id: 103, street: 53 },
    { index: 4, id: 104, street: 61 },
  ],
  props: [{ kind: "lamp", x: 3, y: 3, blocks: false, variant: 0 }],
} as unknown as TownMap;
/** The same town with a sinkhole in neighbourhood 101, its cue on the road at (8, 2). */
const sunk = { ...map, props: [...map.props, { kind: "cue_sinkhole_open", x: 8, y: 2, blocks: false, variant: 0, scar: 101 }] } as TownMap;

describe("the front page's picture", () => {
  it("is of the story's place, at its door", () => {
    expect(focusCell(map, { kind: "place", id: 9 })).toEqual({ cell: 20, pictured: true });
  });
  it("is of a plot being built on in the story's neighbourhood, else its streets", () => {
    expect(focusCell(map, { kind: "hood", id: 101 })).toEqual({ cell: 30, pictured: true });
    expect(focusCell(map, { kind: "hood", id: 102 })).toEqual({ cell: 41, pictured: true });
  });
  it("is of a plot that could be built on when the story is about one: land set aside first, never the player's home", () => {
    expect(focusCell(map, { kind: "plot", id: 103 })).toEqual({ cell: 52, pictured: true });
    // No land set aside: a site, else an ordinary plot of the neighbourhood.
    expect(focusCell(map, { kind: "plot", id: 101 })).toEqual({ cell: 30, pictured: true });
    expect(focusCell(map, { kind: "plot", id: 102 })).toEqual({ cell: 40, pictured: true });
    // No plot at all: its streets.
    expect(focusCell(map, { kind: "plot", id: 104 })).toEqual({ cell: 61, pictured: true });
    expect(focusCell(map, { kind: "plot", id: 999 })).toEqual({ cell: 10, pictured: false });
  });

  it("is of a sinkhole's hole in the story's neighbourhood, before any plot", () => {
    expect(focusCell(sunk, { kind: "hood", id: 101 })).toEqual({ cell: 28, pictured: true });
    expect(focusPoint(sunk, { kind: "hood", id: 101 })).toEqual({ x: 8.5, y: 2.5, pictured: true });
    // Another neighbourhood's story is not about the hole; a place's neither.
    expect(focusCell(sunk, { kind: "hood", id: 102 })).toEqual({ cell: 41, pictured: true });
    expect(focusCell(sunk, { kind: "place", id: 9 })).toEqual({ cell: 20, pictured: true });
  });
  it("falls back to the town hall when the story has no spot, or the layout lacks it", () => {
    expect(focusCell(map, null)).toEqual({ cell: 10, pictured: false });
    expect(focusCell(map, { kind: "place", id: 55 })).toEqual({ cell: 10, pictured: false });
    expect(focusCell(map, { kind: "hood", id: 999 })).toEqual({ cell: 10, pictured: false });
  });
});

describe("the picture's camera", () => {
  it("centres on the building itself (footprint and roof row), not the pavement before its door", () => {
    // Columns 2–7: x 5. The roof row (9) to the footprint's bottom row (13): y 11.5, half the
    // building's height above the door row's middle (13.5) and three rows above its front's (14.5).
    expect(focusPoint(map, { kind: "place", id: 9 })).toEqual({ x: 5, y: 11.5, pictured: true });
  });
  it("centres on a neighbourhood's plot, else the middle of its street cell", () => {
    expect(focusPoint(map, { kind: "hood", id: 101 })).toEqual({ x: 5, y: 3.5, pictured: true });
    expect(focusPoint(map, { kind: "hood", id: 102 })).toEqual({ x: 1.5, y: 4.5, pictured: true });
  });
  it("centres on the town hall's building when the story has no spot, else where a visitor starts", () => {
    expect(focusPoint(map, null)).toEqual({ x: 4.5, y: 2, pictured: false });
    expect(focusPoint(map, { kind: "place", id: 55 })).toEqual({ x: 4.5, y: 2, pictured: false });
    const noHall = { ...map, buildings: map.buildings.filter((b) => b.kind !== "town_hall") } as TownMap;
    expect(focusPoint(noHall, null)).toEqual({ x: 1.5, y: 0.5, pictured: false });
  });
});
