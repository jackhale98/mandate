// Round 11's rooms: the market and the hotel against the engine's own views (fixtures/places-round11.json, written by
// crates/mandate-wasm/tests/interior_views.rs), and every recipe of the round (the university, the tech campus, the
// assemblies' gallery, the executive residence and the back room too) with a room full of people: each arrangement
// seats everyone apart and leaves every hotspot a tile a tap lands on.
import { describe, expect, it } from "vitest";
import type { PlacePanelView } from "../engine/protocol/PlacePanelView";
import { composeInterior, interiorSeed, paletteData } from "../../../tools/pixelkit/art/mandate/pack";
import { RECIPES } from "../../../tools/pixelkit/art/mandate/interiorsContent";
import type { HotspotDef, InteriorRecipe } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { castRoom } from "./cast";
import { InteriorScene } from "./interiorScene";
import { hotspotOffers, placedVerbs, type HotspotContext } from "./offers";
import { enterable, recipeFromView } from "./recipes";
import { tapTarget, TILE_PX } from "./tap";
import places from "./fixtures/places-round11.json";

type Kind = "market" | "hotel";
const views = places as unknown as Record<Kind, PlacePanelView>;
const ROUND_11 = ["market", "hotel", "university", "tech_campus", "assembly", "executive_residence", "back_room"];
const { palette, lightness } = paletteData();

const roomOf = (v: PlacePanelView) => {
  const recipe = recipeFromView(v.interior);
  if (!recipe || v.location.location.type !== "place") throw new Error("no room");
  return { recipe, room: composeInterior(recipe, interiorSeed(31337, v.location.location.place), palette, lightness) };
};
const recipeOf = (id: string): InteriorRecipe => {
  const r = RECIPES.find((x) => x.id === `interior.${id}`);
  if (!r) throw new Error(id);
  return r;
};
const castOf = (v: PlacePanelView) => v.people.map((p, i) => ({ key: p.id !== null ? `c${p.id}` : `a${p.ambient_slot ?? i}`, hereAs: v.here_as[i] ?? "visitor" }));
const at = (v: PlacePanelView, id: string, more: Partial<HotspotContext> = {}) => {
  const { room } = roomOf(v);
  const h: HotspotDef | undefined = room.hotspots.find((x) => x.id === id);
  if (!h) throw new Error(id);
  return hotspotOffers(h, v, { inCampaign: false, placed: placedVerbs(room.hotspots), ...more });
};

describe("round 11's rooms come with their place views", () => {
  it("each view carries its recipe, which the client can draw, and everyone there gets a tile of their own", () => {
    for (const [kind, v] of Object.entries(views)) {
      expect(enterable(v.interior), kind).toBe(`interior.${kind}`);
      const { recipe, room } = roomOf(v);
      const cast = castOf(v);
      const placed = castRoom(room, recipe, cast, { fullStaff: true });
      for (const c of cast) expect(placed.some((p) => p.key === c.key), `${kind}: ${c.key}`).toBe(true);
      expect(new Set(placed.map((p) => `${p.x},${p.y}`)).size, kind).toBe(placed.length);
    }
  });

  it("puts who works there where they work: a trader behind a stall, the manager at the desk", () => {
    for (const [kind, spots] of [
      ["market", ["trader1", "trader2", "trader3", "trader4", "trader5", "tea_seller"]],
      ["hotel", ["desk"]],
    ] as const) {
      const v = views[kind];
      const { recipe, room } = roomOf(v);
      const cast = castOf(v);
      const placed = castRoom(room, recipe, cast, { fullStaff: true });
      const first = cast.find((c) => c.hereAs === "works");
      expect(spots as readonly (string | null | undefined)[], kind).toContain(placed.find((p) => p.key === first?.key)?.spot);
    }
  });

  it("gives whoever heads or founded a place its own desk: the dean, the founder, the host by the fire", () => {
    for (const [id, hereAs, spot] of [
      ["university", "presiding", "dean"],
      ["tech_campus", "works", "founder"],
      ["executive_residence", "presiding", "host"],
    ] as const) {
      const recipe = recipeOf(id);
      const placed = castRoom(composeInterior(recipe, 7, palette, lightness), recipe, [{ key: "a0", hereAs: "visitor" }, { key: "c1", hereAs }], { fullStaff: true });
      expect(placed.find((p) => p.key === "c1")?.spot, id).toBe(spot);
    }
  });
});

describe("round 11's hotspots", () => {
  it("has the market's deals at a table, its talk at the tea stall, and market day at the stalls", () => {
    const v = views.market;
    expect(at(v, "market_table").actions).toEqual(["lobby", "trade_favor"]);
    expect(at(v, "tea_stall").services).toEqual(["overheard"]);
    const day = { id: 1, today: true, place: v.location } as unknown as NonNullable<HotspotContext["events"]>[number];
    expect(at(v, "stalls", { events: [day] }).events.length).toBe(1);
  });

  it("has the hotel's dinner in the function room and a word with whoever has the desk", () => {
    const v = views.hotel;
    expect(at(v, "function_room").actions).toEqual(["fundraise"]);
    const { recipe, room } = roomOf(v);
    const placed = castRoom(room, recipe, castOf(v), { fullStaff: true });
    const seated = Object.fromEntries(placed.filter((p) => !p.extra && p.spot !== null).map((p) => [p.spot as string, p.key]));
    expect(seated.desk).toBeDefined();
    expect(at(v, "hotel_desk", { seated }).talk?.key).toBe(seated.desk);
  });

  it("has each place's visits where they happen, in every arrangement", () => {
    for (const [id, verb, where] of [
      ["university", "verb.visit_service", ["porters_desk"]],
      ["university", "verb.talk_to_head", ["deans_desk"]],
      ["university", "verb.meet_young_staff", ["common_room"]],
      ["tech_campus", "verb.meet_young_staff", ["beanbags", "table_tennis"]],
      ["assembly", "verb.public_gallery", ["gallery"]],
      ["executive_residence", "verb.be_seen", ["visitors_book"]],
    ] as const) {
      for (let seed = 1; seed <= 12; seed++) {
        const named = composeInterior(recipeOf(id), seed, palette, lightness).hotspots.filter((h) => h.verbs?.includes(verb));
        expect(named.length, `${id} seed ${seed}: ${verb}`).toBe(1);
        expect(where as readonly string[]).toContain(named[0]?.id);
      }
    }
  });
});

describe("every room full of people", () => {
  it("leaves the player a way from the door to every hotspot, whoever stands on every spot (every recipe, 40 seeds)", () => {
    for (const recipe of RECIPES) {
      for (let seed = 1; seed <= 40; seed++) {
        const room = composeInterior(recipe, seed, palette, lightness);
        const scene = new InteriorScene(room);
        scene.setOccupied(room.spots.filter((s) => s.role !== "player"));
        for (const h of room.hotspots) expect(scene.route(h.stand), `${recipe.id} seed ${seed}: ${h.id}`).not.toBeNull();
      }
    }
  });
});

describe("round 11's rooms full of people", () => {
  it("leave every hotspot a tile a tap lands on, and keep its stand free (every arrangement, 40 seeds)", () => {
    for (const recipe of ROUND_11.map(recipeOf)) {
      for (let seed = 1; seed <= 40; seed++) {
        const room = composeInterior(recipe, seed, palette, lightness);
        const hereAs = (role: string) => (role === "head" ? "presiding" : role === "public" || role === "patron" ? "visitor" : "works");
        const cast = room.spots.map((s, i) => ({ key: `a${i}`, hereAs: hereAs(s.role) }));
        const people = castRoom(room, recipe, cast, { fullStaff: true });
        expect(new Set(people.map((p) => `${p.x},${p.y}`)).size, `${recipe.id} seed ${seed}`).toBe(people.length);
        for (const h of room.hotspots) {
          expect(people.some((p) => p.x === h.stand.x && p.y === h.stand.y), `${recipe.id} seed ${seed}: someone stands at ${h.id}`).toBe(false);
          const tiles: [number, number][] = [];
          for (let y = h.y; y < h.y + h.h; y++) for (let x = h.x; x < h.x + h.w; x++) tiles.push([x, y]);
          if (h.y === 0) for (let x = h.x; x < h.x + h.w; x++) tiles.push([x, -1]);
          const hit = tiles.some(([x, y]) => {
            const t = tapTarget(room, room.hotspots, people, x * TILE_PX + 8, y * TILE_PX + 8);
            return t?.kind === "hotspot" && t.id === h.id;
          });
          expect(hit, `${recipe.id} seed ${seed}: ${h.id}`).toBe(true);
        }
      }
    }
  });
});
