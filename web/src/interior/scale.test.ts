import { describe, expect, it } from "vitest";
import { composeInterior, interiorSeed, paletteData } from "../../../tools/pixelkit/art/mandate/pack";
import { RECIPES } from "../../../tools/pixelkit/art/mandate/interiorsContent";
import { recipeFor } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { iconSizes, ICONS } from "./labels";
import { INTEGER_SHARE, MAX_CSS_PER_ART, roomZoom } from "./scale";

// How big a room is drawn (M6 checklist, "Interiors: the room fills the phone"): round 9's and round 10's rooms on
// phones and desktops. The view is the stage between the where-you-are label and the List/Leave bar.
const { palette, lightness } = paletteData();
const ROOMS = ["news_office", "party_office", "community_centre", "union_hall", "works", "clinic", "school", "business_association"].map((k) => {
  const r = recipeFor(RECIPES, `interior.${k}`);
  if (!r) throw new Error(k);
  return { k, room: composeInterior(r, interiorSeed(7, 4), palette, lightness) };
});
// CSS px of the stage, and device px per CSS px.
const PHONES = [
  { w: 390, h: 680, dpr: 2.625 },
  { w: 390, h: 680, dpr: 3 },
  { w: 412, h: 750, dpr: 2.625 },
  { w: 360, h: 600, dpr: 3 },
  { w: 375, h: 560, dpr: 2 },
  { w: 360, h: 560, dpr: 2 },
];
const DESKTOPS = [
  { w: 1280, h: 560, dpr: 1 },
  { w: 1920, h: 900, dpr: 1 },
  { w: 2560, h: 1300, dpr: 1 },
  { w: 1440, h: 760, dpr: 2 },
];
const zoomOf = (v: { w: number; h: number; dpr: number }, room: { w: number; h: number; floor: { x: number } }) => roomZoom({ w: Math.round(v.w * v.dpr), h: Math.round(v.h * v.dpr) }, room, v.dpr, room.floor.x);

describe("a room fills a phone", () => {
  for (const v of PHONES) {
    for (const { k, room } of ROOMS) {
      it(`${k} on a ${v.w} × ${v.h} phone at ${v.dpr}×: edge to edge, floor and walls whole`, () => {
        const z = zoomOf(v, room);
        const css = z / v.dpr;
        // It fills the width (the frame beside the walls may be cropped)...
        expect(room.w * css, `${room.w} art px at ${css.toFixed(2)}`).toBeGreaterThanOrEqual(v.w * INTEGER_SHARE);
        // ...and the floor and walls are on screen.
        expect((room.w - 2 * room.floor.x) * css).toBeLessThanOrEqual(v.w + 1e-6);
        expect(room.h * css).toBeLessThanOrEqual(v.h + 1e-6);
      });
    }
  }

  it("is a whole number of device pixels per art pixel where that nearly fills: the party office on a 390 px phone", () => {
    const party = ROOMS.find((r) => r.k === "party_office")?.room;
    if (!party) throw new Error("party office");
    // At 2.625: 4 drew it three-quarters wide; 5 fills it with a pixel and a half of the frame cropped each side.
    expect(zoomOf({ w: 390, h: 680, dpr: 2.625 }, party)).toBe(5);
    expect(zoomOf({ w: 390, h: 680, dpr: 3 }, party)).toBe(6);
  });

  it("is the exact fit (nearest-neighbour) only on a screen of two or more device px per CSS px", () => {
    for (const v of [...PHONES, ...DESKTOPS]) {
      for (const { room } of ROOMS) {
        const z = zoomOf(v, room);
        if (!Number.isInteger(z)) {
          expect(v.dpr).toBeGreaterThanOrEqual(2);
          // Only when a whole number would leave a gap.
          expect(Math.floor(z)).toBeLessThan(z * INTEGER_SHARE);
        }
      }
    }
  });
});

describe("a room on a desktop", () => {
  for (const v of DESKTOPS) {
    it(`keeps a sensible size on a ${v.w} × ${v.h} view at ${v.dpr}×`, () => {
      for (const { k, room } of ROOMS) {
        const z = zoomOf(v, room);
        if (v.dpr === 1) expect(Number.isInteger(z), k).toBe(true);
        expect(z / v.dpr, k).toBeLessThanOrEqual(MAX_CSS_PER_ART);
        expect(room.h * (z / v.dpr), k).toBeLessThanOrEqual(v.h);
        // Big enough to read: at least two CSS px per art pixel on these views.
        expect(z / v.dpr, k).toBeGreaterThanOrEqual(2);
      }
    });
  }
});

describe("icons grow with the room", () => {
  it("at the old phone scale they are their base size; bigger rooms, bigger icons, within limits; the dot stays round", () => {
    expect(iconSizes(1.5)).toEqual(ICONS);
    const phone = iconSizes(5 / 2.625);
    expect(phone.dot.w).toBeGreaterThan(ICONS.dot.w);
    expect(phone.alert.w).toBeGreaterThan(ICONS.alert.w);
    const big = iconSizes(MAX_CSS_PER_ART);
    expect(big.alert.w).toBeLessThanOrEqual(ICONS.alert.w * 1.5);
    for (const s of [phone, big]) {
      expect(s.dot.w).toBe(s.dot.h);
      expect(s.dot.w).toBeLessThan(s.alert.w);
    }
  });
});
