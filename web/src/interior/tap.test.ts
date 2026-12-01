import { describe, expect, it } from "vitest";
import { composeInterior, interiorSeed, paletteData } from "../../../tools/pixelkit/art/mandate/pack";
import { RECIPES } from "../../../tools/pixelkit/art/mandate/interiorsContent";
import { recipeFor } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { playerSeat, retargetHotspots } from "./seat";
import { tagTapTarget, tapTarget, TILE_PX } from "./tap";

const { palette, lightness } = paletteData();
const recipe = recipeFor(RECIPES, "interior.council_chamber");
if (!recipe) throw new Error("chamber");
const T = TILE_PX;

describe("a tap on your own desk in the chamber", () => {
  for (const seed of [1, 2, 3, 4, 5, 6]) {
    const room = composeInterior(recipe, interiorSeed(seed, 4), palette, lightness);
    const variant = room.picks["choice:benches"];
    const ps = playerSeat(room);
    if (!ps) throw new Error("player spot");
    const hotspots = retargetHotspots(room, room.hotspots);
    const vote = hotspots.find((h) => h.id === "vote");
    if (!vote) throw new Error("vote hotspot");
    // Someone standing on the tile behind the seat: their figure reaches up over the seat's lower part.
    const behind = { key: "c7", x: ps.seat.x, y: ps.seat.y + 1 };

    it(`is yours where a neighbour's figure reaches over it (${variant}, seed ${seed})`, () => {
      // The seat's tile, in its lower half where the neighbour's figure box reaches: the seat's, not theirs.
      expect(tapTarget(room, hotspots, [behind], ps.seat.x * T + 8, ps.seat.y * T + 12)).toEqual({ kind: "hotspot", id: "vote" });
      // The desk in front of the seat too.
      expect(tapTarget(room, hotspots, [behind], vote.x * T + 8, vote.y * T + 8)).toEqual({ kind: "hotspot", id: "vote" });
    });

    it(`still talks to the neighbour when the tap is clearly on them (${variant}, seed ${seed})`, () => {
      expect(tapTarget(room, hotspots, [behind], behind.x * T + 8, behind.y * T + 8)).toEqual({ kind: "person", key: "c7" });
    });

    it(`is the seat's even with no one near, and nothing else's elsewhere (${variant}, seed ${seed})`, () => {
      expect(tapTarget(room, hotspots, [], ps.seat.x * T + 8, ps.seat.y * T + 8)).toEqual({ kind: "hotspot", id: "vote" });
      // A far corner of the room is neither.
      expect(tapTarget(room, hotspots, [behind], 0.5 * T, (room.rows - 0.5) * T)).toBeNull();
    });
  }

  it("gives a tag lying over your desk to the desk, unless its person sits beside it", () => {
    const room = composeInterior(recipe, interiorSeed(1, 4), palette, lightness);
    const ps = playerSeat(room);
    if (!ps) throw new Error("player spot");
    const hotspots = retargetHotspots(room, room.hotspots);
    const far = { key: "c9", x: ps.seat.x, y: ps.seat.y + 3 };
    const beside = { key: "c8", x: ps.seat.x + 1, y: ps.seat.y };
    expect(tagTapTarget(room, hotspots, [far, beside], far, ps.seat.x * T + 8, ps.seat.y * T + 8)).toEqual({ kind: "hotspot", id: "vote" });
    expect(tagTapTarget(room, hotspots, [far, beside], beside, ps.seat.x * T + 8, ps.seat.y * T + 8)).toEqual({ kind: "person", key: "c8" });
  });

  it("leaves scenery staff alone and a person on the desk tile itself to talk to", () => {
    const room = composeInterior(recipe, interiorSeed(1, 4), palette, lightness);
    const ps = playerSeat(room);
    if (!ps) throw new Error("player spot");
    const hotspots = retargetHotspots(room, room.hotspots);
    const staff = { key: "x:clerk", x: ps.seat.x, y: ps.seat.y + 1, extra: true };
    expect(tapTarget(room, hotspots, [staff], ps.seat.x * T + 8, ps.seat.y * T + 12)).toEqual({ kind: "hotspot", id: "vote" });
    expect(tapTarget(room, hotspots, [staff], staff.x * T + 8, staff.y * T + 8)).toBeNull();
  });
});

describe("a hotspot is always reachable by a tap (the party office's accounts)", () => {
  const party = recipeFor(RECIPES, "interior.party_office");
  if (!party) throw new Error("party office");
  const room = composeInterior(party, interiorSeed(1, 9), palette, lightness);
  const accounts = room.hotspots.find((h) => h.id === "accounts");
  if (!accounts) throw new Error("accounts hotspot");
  const files = room.spots.find((s) => s.id === "files");
  const chair = room.spots.find((s) => s.id === "chair");
  if (!files || !chair) throw new Error("spots");
  const centre = { px: accounts.x * T + 8, py: accounts.y * T + 8 };

  it("is the accounts' where someone standing in front reaches over them", () => {
    // Someone at the cabinets' stand: their figure's box covers the cabinet's tile above it.
    const there = { key: "c3", x: accounts.stand.x, y: accounts.stand.y };
    expect(tapTarget(room, room.hotspots, [there], centre.px, centre.py)).toEqual({ kind: "hotspot", id: "accounts" });
    // Their own tile is still theirs, and the back wall above the cabinets is the accounts' too.
    expect(tapTarget(room, room.hotspots, [there], there.x * T + 8, there.y * T + 8)).toEqual({ kind: "person", key: "c3" });
    expect(tapTarget(room, room.hotspots, [there], centre.px, -4)).toEqual({ kind: "hotspot", id: "accounts" });
  });

  it("is the accounts' where a name tag lies over them; the tag is its person's elsewhere", () => {
    const visitor = { key: "c4", x: files.x, y: files.y };
    expect(tagTapTarget(room, room.hotspots, [visitor], visitor, centre.px, centre.py)).toEqual({ kind: "hotspot", id: "accounts" });
    expect(tagTapTarget(room, room.hotspots, [visitor], visitor, visitor.x * T + 8, (visitor.y - 1) * T + 8)).toEqual({ kind: "person", key: "c4" });
    // The chair's tag over their own desk stays the chair's.
    const head = { key: "c5", x: chair.x, y: chair.y };
    const desk = room.hotspots.find((h) => h.id === "chairs_desk");
    if (!desk) throw new Error("chair's desk");
    expect(tagTapTarget(room, room.hotspots, [head], head, desk.x * T + 8, desk.y * T + 8)).toEqual({ kind: "person", key: "c5" });
  });
});
