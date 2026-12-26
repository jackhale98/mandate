// Round 10's rooms against the engine's own views (fixtures/places-round10.json, written by
// crates/mandate-wasm/tests/interior_views.rs): the works (one recipe for the factory, the mill, the mine and
// the port), the clinic, the school and the business association. Each recipe comes with its view and
// composes; whoever heads the place (the manager, the doctor, the head, the chair) takes the head's spot; a
// hotspot's verbs are the view's visit verbs it names (an arc's beats by their button key), and an agenda
// hotspot lists the rest.
import { describe, expect, it } from "vitest";
import type { PlacePanelView } from "../engine/protocol/PlacePanelView";
import type { TalkHereView } from "../engine/protocol/TalkHereView";
import type { VerbOfferView } from "../engine/protocol/VerbOfferView";
import { composeInterior, interiorSeed, paletteData } from "../../../tools/pixelkit/art/mandate/pack";
import type { HotspotDef } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { castRoom, rankCast } from "./cast";
import { tapTarget, TILE_PX } from "./tap";
import { hotspotOffers, offersSomething, placedVerbs, type HotspotContext } from "./offers";
import { enterable, recipeFromView } from "./recipes";
import places from "./fixtures/places-round10.json";

type Kind = "works" | "clinic" | "school" | "business_association";
const views = places as unknown as Record<Kind, PlacePanelView>;
const { palette, lightness } = paletteData();

const roomOf = (v: PlacePanelView) => {
  const recipe = recipeFromView(v.interior);
  if (!recipe || v.location.location.type !== "place") throw new Error("no room");
  return { recipe, room: composeInterior(recipe, interiorSeed(31337, v.location.location.place), palette, lightness) };
};
const spot = (v: PlacePanelView, id: string): HotspotDef => {
  const h = roomOf(v).room.hotspots.find((x) => x.id === id);
  if (!h) throw new Error(id);
  return h;
};
/** The context the room gives its hotspots: the verbs its hotspots name. */
const ctxOf = (v: PlacePanelView, more: Partial<HotspotContext> = {}): HotspotContext => ({ inCampaign: false, placed: placedVerbs(roomOf(v).room.hotspots), ...more });
const verbs = (v: PlacePanelView, id: string, more: Partial<HotspotContext> = {}) => hotspotOffers(spot(v, id), v, ctxOf(v, more)).verbs.map((x) => x.verb);
const arcVerb = (n: number, key: string): VerbOfferView => ({ verb: `verb.arc.${n}.stage.beat`, name_key: key, halves: 1, health: 0, late_night: false, available: true, blocked_key: null, risk: null });

describe("round 10's rooms come with their place views", () => {
  it("each of the four views carries its recipe (the works' for a factory, a mill, a mine or a port), which the client can draw", () => {
    for (const [kind, v] of Object.entries(views)) {
      expect(enterable(v.interior), kind).toBe(`interior.${kind}`);
      expect(roomOf(v).room.hotspots.length, kind).toBeGreaterThan(0);
    }
    expect(["factory", "mill", "mine", "quarry", "oil_field", "port"]).toContain(views.works.location.kind_key);
  });

  it("seats whoever heads the place at the head's spot: the manager's desk, the consulting room door, the top table, the chair's desk", () => {
    for (const [kind, head] of [
      ["works", "manager"],
      ["clinic", "doctor"],
      ["school", "head"],
      ["business_association", "chair"],
    ] as const) {
      const v = views[kind];
      const { recipe, room } = roomOf(v);
      const cast = v.people.map((p, i) => ({ key: p.id !== null ? `c${p.id}` : `a${p.ambient_slot ?? i}`, hereAs: v.here_as[i] ?? "visitor" }));
      const presiding = cast.find((c) => c.hereAs === "presiding");
      expect(presiding, kind).toBeDefined();
      const placed = castRoom(room, recipe, cast, { fullStaff: true });
      expect(placed.find((p) => p.key === presiding?.key)?.spot, kind).toBe(head);
      expect(new Set(placed.map((p) => `${p.x},${p.y}`)).size, kind).toBe(placed.length);
      // By day the staff spots are filled: the floor is worked, reception staffed.
      expect(placed.some((p) => p.extra && p.role === "worker"), kind).toBe(true);
    }
  });
});

describe("round 10's hotspots", () => {
  it("has the works' visits where they happen: the tour on the shop floor, listening and the photo at the gate; the clocking-in board lists none of them twice", () => {
    const v = views.works;
    expect(verbs(v, "shop_floor")).toEqual(["verb.tour_works"]);
    expect(verbs(v, "works_gate")).toEqual(["verb.listen_at_gate", "verb.photo_op_gate"]);
    expect(verbs(v, "clocking_board")).toEqual([]);
    // With nothing on the agenda, the board is not offered.
    expect(offersSomething(hotspotOffers(spot(v, "clocking_board"), v, ctxOf(v)))).toBe(false);
  });

  it("puts an arc's visit beats at the hotspot naming their button (the plant's gate at the gate, its tour on the floor), and any other at the agenda", () => {
    const base = views.works;
    const v: PlacePanelView = { ...base, verbs: [...base.verbs, arcVerb(1, "visit-arc-plant-gate"), arcVerb(1, "visit-arc-plant-tour"), arcVerb(2, "visit-arc-buyer-walk")] };
    expect(verbs(v, "works_gate")).toEqual(["verb.listen_at_gate", "verb.photo_op_gate", "verb.arc.1.stage.beat"]);
    expect(hotspotOffers(spot(v, "shop_floor"), v, ctxOf(v)).verbs.map((x) => x.name_key)).toEqual(["verb-tour_works", "visit-arc-plant-tour"]);
    expect(hotspotOffers(spot(v, "clocking_board"), v, ctxOf(v)).verbs.map((x) => x.name_key)).toEqual(["visit-arc-buyer-walk"]);
    // Without the room's context an agenda hotspot lists every verb (as before round 10).
    expect(hotspotOffers(spot(v, "clocking_board"), v).verbs.length).toBe(v.verbs.length);
  });

  it("has the clinic's: the service at reception, the doctor at the consulting room, an hour in the waiting room at the waiting list", () => {
    const base = views.clinic;
    expect(verbs(base, "reception")).toEqual(["verb.visit_service"]);
    expect(verbs(base, "consulting_room")).toEqual(["verb.talk_to_head"]);
    const v: PlacePanelView = { ...base, verbs: [...base.verbs, arcVerb(3, "visit-arc-newcomers-wait")] };
    expect(hotspotOffers(spot(v, "waiting_list"), v, ctxOf(v)).verbs.map((x) => x.name_key)).toEqual(["visit-arc-newcomers-wait"]);
  });

  it("has the school's: the service at the noticeboard, the head at their office, an arc's hall meeting at the lectern", () => {
    const v = views.school;
    expect(verbs(v, "school_notices")).toEqual(["verb.visit_service"]);
    expect(verbs(v, "heads_office")).toEqual(["verb.talk_to_head"]);
    const meeting = { kind: "scene" as const, title_key: "arc-x-title", args: {}, due: null, days_left: 2, target: { type: "scene" as const, arc: 4, beat: "meeting.room", place: v.location.location }, arc: 4 };
    const lectern = hotspotOffers(spot(v, "school_lectern"), v, ctxOf(v, { needs: [meeting] }));
    expect(lectern.scenes.map((n) => n.arc)).toEqual([4]);
    expect(lectern.verbs).toEqual([]);
  });

  it("has the business association's: fundraising at the chair's desk, lobbying at the members' table, which also has the agenda", () => {
    const v = views.business_association;
    expect(hotspotOffers(spot(v, "chairs_desk"), v, ctxOf(v)).actions).toEqual(["fundraise"]);
    const table = spot(v, "members_table");
    expect(table.agenda).toBe(true);
    expect(hotspotOffers(table, v, ctxOf(v)).actions).toEqual(["lobby", "trade_favor"]);
  });
});

describe("a talk beat at a hotspot (small notes 8)", () => {
  const beat = (person: number, b: string): TalkHereView => ({ person, label: { key: `talk-arc-plant-${b}`, args: {} }, arc: 7, stage: "notice", beat: b, topic: `arc.7.notice.${b}` });

  it("offers a word at the manager's desk and the steward's corner with whoever the room seated there, and their talk beats here", () => {
    const base = views.works;
    const { recipe, room } = roomOf(base);
    const cast = base.people.map((p, i) => ({ key: p.id !== null ? `c${p.id}` : `a${p.ambient_slot ?? i}`, hereAs: base.here_as[i] ?? "visitor" }));
    const placed = castRoom(room, recipe, cast, { fullStaff: true });
    const seated = Object.fromEntries(placed.filter((p) => !p.extra && p.spot !== null).map((p) => [p.spot as string, p.key]));
    const manager = seated.manager;
    expect(manager, "someone presides at the works").toBeDefined();
    const id = Number((manager ?? "c0").slice(1));
    const v: PlacePanelView = { ...base, talks_here: [beat(id, "need"), beat(id + 100000, "short")] };
    const desk = hotspotOffers(spot(v, "managers_desk"), v, ctxOf(v, { seated }));
    expect(desk.talk?.key).toBe(manager);
    // Only the beats with the one who sits there.
    expect(desk.talk?.beats.map((b) => b.beat)).toEqual(["need"]);
    expect(offersSomething(desk)).toBe(true);
    // The steward's corner: whoever sits on the steward's spot, if anyone.
    const corner = hotspotOffers(spot(v, "stewards_corner"), v, ctxOf(v, { seated }));
    expect(corner.talk?.key ?? null).toBe(seated.steward ?? null);
    // Nobody seated there: the hotspot offers nothing and is not shown.
    const empty = hotspotOffers(spot(v, "managers_desk"), v, ctxOf(v, { seated: {} }));
    expect(empty.talk).toBeNull();
    expect(offersSomething(empty)).toBe(false);
    // Other hotspots have no word to offer.
    expect(hotspotOffers(spot(v, "shop_floor"), v, ctxOf(v, { seated })).talk).toBeNull();
  });

  it("seats whoever has a talk beat here first, so the steward's corner is theirs", () => {
    const base = views.works;
    const { recipe, room } = roomOf(base);
    // Three people who work here; the third has the arc's word with the player (as the room ranks them).
    const cast = [
      { key: "c1", hereAs: "works" },
      { key: "c2", hereAs: "works" },
      { key: "c3", hereAs: "works" },
    ];
    const placed = castRoom(room, recipe, rankCast(cast, new Set(["c3"]), new Set(["c2"])), { fullStaff: false });
    expect(placed.find((p) => p.key === "c3")?.spot).toBe("steward");
    // Then the "!", then the rest, in the engine's order.
    expect(rankCast(cast, new Set(["c3"]), new Set(["c2"])).map((p) => p.key)).toEqual(["c3", "c2", "c1"]);
  });
});

describe("round 10's rooms on a phone", () => {
  it("leave every hotspot a tile a tap lands on, with the room full of people by day (every arrangement)", () => {
    for (const [kind, v] of Object.entries(views)) {
      const { recipe } = roomOf(v);
      for (let seed = 1; seed <= 40; seed++) {
        const room = composeInterior(recipe, seed, palette, lightness);
        // Everyone the room could hold: a visitor on every public spot, staff on every other.
        const cast = room.spots.filter((s) => s.role !== "player").map((s, i) => ({ key: `a${i}`, hereAs: s.role === "head" ? "presiding" : s.role === "public" ? "visitor" : "works" }));
        const people = castRoom(room, recipe, cast, { fullStaff: true });
        for (const h of room.hotspots) {
          const tiles: [number, number][] = [];
          for (let y = h.y; y < h.y + h.h; y++) for (let x = h.x; x < h.x + h.w; x++) tiles.push([x, y]);
          // A hotspot against the back wall is tapped on the wall above it too.
          if (h.y === 0) for (let x = h.x; x < h.x + h.w; x++) tiles.push([x, -1]);
          const hit = tiles.some(([x, y]) => {
            const t = tapTarget(room, room.hotspots, people, x * TILE_PX + 8, y * TILE_PX + 8);
            return t?.kind === "hotspot" && t.id === h.id;
          });
          expect(hit, `${kind} seed ${seed}: ${h.id}`).toBe(true);
        }
      }
    }
  });
});
