// Round 9's rooms against the engine's own views (fixtures/places.json, written
// by crates/mandate-wasm/tests/interior_views.rs): each place's recipe comes
// with its view and composes; whoever heads the place takes the head's desk;
// the hotspots offer what the view offers now (advertising only in a
// campaign), and an agenda hotspot also carries the place's visits, scenes and
// today's events there.
import { describe, expect, it } from "vitest";
import type { CalendarEventView } from "../engine/protocol/CalendarEventView";
import type { NeedView } from "../engine/protocol/NeedView";
import type { PlacePanelView } from "../engine/protocol/PlacePanelView";
import type { PocketView } from "../engine/protocol/PocketView";
import { composeInterior, interiorSeed, paletteData } from "../../../tools/pixelkit/art/mandate/pack";
import type { HotspotDef } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { castRoom } from "./cast";
import { hotspotOffers, offersSomething } from "./offers";
import { enterable, recipeFromView } from "./recipes";
import places from "./fixtures/places.json";
import pocketFixture from "../components/fixtures/pocket/pocket.json";

const views = places as unknown as Record<"news_office" | "party_office" | "community_centre" | "union_hall", PlacePanelView>;
const pocket = pocketFixture as unknown as PocketView;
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

describe("round 9's rooms come with their place views", () => {
  it("each of the four views carries its recipe, which the client can draw", () => {
    for (const [kind, v] of Object.entries(views)) {
      expect(enterable(v.interior), kind).toBe(`interior.${kind}`);
      const { room } = roomOf(v);
      expect(room.hotspots.length, kind).toBeGreaterThan(0);
    }
  });

  it("seats whoever heads the place at the head's desk (the editor, the steward); staff and visitors elsewhere", () => {
    for (const [kind, head] of [
      ["news_office", "editor"],
      ["union_hall", "steward"],
    ] as const) {
      const v = views[kind];
      const { recipe, room } = roomOf(v);
      const cast = v.people.map((p, i) => ({ key: p.id !== null ? `c${p.id}` : `a${p.ambient_slot ?? i}`, hereAs: v.here_as[i] ?? "visitor" }));
      const presiding = cast.find((c) => c.hereAs === "presiding");
      expect(presiding, kind).toBeDefined();
      const placed = castRoom(room, recipe, cast, { fullStaff: true });
      expect(placed.find((p) => p.key === presiding?.key)?.spot, kind).toBe(head);
      // No two on one tile; scenery fills the free staff spots by day.
      expect(new Set(placed.map((p) => `${p.x},${p.y}`)).size).toBe(placed.length);
      expect(placed.some((p) => p.extra && p.role === "worker"), kind).toBe(true);
    }
    // The community centre's organiser works there: the top table's middle.
    const v = views.community_centre;
    const { recipe, room } = roomOf(v);
    const placed = castRoom(room, recipe, v.people.map((p, i) => ({ key: `c${p.id ?? i}`, hereAs: v.here_as[i] ?? "visitor" })));
    expect(placed.find((p) => !p.extra)?.spot).toBe("top1");
  });
});

describe("hotspotOffers", () => {
  it("offers the press and the leak at the editor's desk; the paper and its files at the front desk, advertising only in a campaign", () => {
    const v = views.news_office;
    expect(hotspotOffers(spot(v, "editor_desk"), v, { inCampaign: false }).actions).toEqual(["press", "leak_file"]);
    const front = spot(v, "front_desk");
    expect(hotspotOffers(front, v, { inCampaign: false })).toMatchObject({ actions: ["investigate"], services: ["newspaper"] });
    expect(hotspotOffers(front, v, { inCampaign: true }).actions).toEqual(["advertise", "investigate"]);
  });

  it("offers fundraising at the chair's desk (by day and late), the polls at the canvass map, the funds at the accounts", () => {
    const v = views.party_office;
    expect(hotspotOffers(spot(v, "chairs_desk"), v).actions).toEqual(["fundraise"]);
    expect(hotspotOffers(spot(v, "canvass_map"), v).services).toEqual(["internal_polls"]);
    expect(hotspotOffers(spot(v, "accounts"), v).actions).toEqual(["dip_funds"]);
  });

  it("offers the public meeting at the lectern, lobbying and the old archive at the steward's table, the talk at the tea urn", () => {
    expect(hotspotOffers(spot(views.community_centre, "lectern"), views.community_centre).actions).toEqual(["town_hall"]);
    expect(hotspotOffers(spot(views.union_hall, "stewards_table"), views.union_hall).actions).toEqual(["lobby", "trade_favor", "investigate"]);
    expect(hotspotOffers(spot(views.union_hall, "tea_urn"), views.union_hall).services).toEqual(["overheard"]);
  });

  it("hides what the view does not offer now: a hotspot with nothing left is not offered", () => {
    const v = { ...views.news_office, actions: [], services: [] };
    const front = hotspotOffers(spot(v, "front_desk"), v, { inCampaign: true });
    expect(offersSomething(front)).toBe(false);
  });

  it("carries the place's agenda at an agenda hotspot only: visits, scenes and today's events held here", () => {
    const base = views.community_centre;
    const verb = { verb: "verb.arc_visit", name_key: "visit-arc-x", halves: 1, health: 0, late_night: false, available: true, blocked_key: null, risk: null };
    const decision = pocket.decisions[0];
    const v: PlacePanelView = { ...base, verbs: [verb], decisions_here: decision ? [decision] : [] };
    // Today's event held here (the pocket's fortnight, moved here for the test), one held elsewhere, one gone ahead on its own date.
    const market = pocket.fortnight[0] as CalendarEventView;
    const here: CalendarEventView = { ...market, id: "event.meeting_night", place: base.location };
    const past: CalendarEventView = { ...here, id: "event.past", today: false };
    const ctx = { inCampaign: false, events: [market, here, past] };
    const lectern = hotspotOffers(spot(v, "lectern"), v, ctx);
    expect(lectern.verbs.map((x) => x.verb)).toEqual(["verb.arc_visit"]);
    expect(lectern.decisions.length).toBe(decision ? 1 : 0);
    expect(lectern.events.map((e) => e.id)).toEqual(["event.meeting_night"]);
    // The union hall's tea urn is not where the agenda is had.
    const u: PlacePanelView = { ...views.union_hall, verbs: [verb] };
    expect(hotspotOffers(spot(u, "tea_urn"), u, ctx)).toMatchObject({ verbs: [], decisions: [], events: [] });
    expect(hotspotOffers(spot(u, "stewards_table"), u, ctx).verbs.length).toBe(1);
  });

  it("lists an arc's scene at its place's agenda hotspot (the hall meeting at the lectern, the steward's table)", () => {
    const hall = views.community_centre;
    const union = views.union_hall;
    const scene = (arc: number, place: PlacePanelView["location"]["location"] | null): NeedView => ({
      kind: "scene",
      title_key: "arc-x-title",
      args: {},
      due: null,
      days_left: 2,
      target: { type: "scene", arc, beat: "meeting.hall", place },
      arc,
    });
    // One held in the hall, one at the union hall, one with no place (it is opened from Today only).
    const needs = [scene(1, hall.location.location), scene(2, union.location.location), scene(3, null)];
    const ctx = { inCampaign: false, needs };
    // Nothing else on the lectern's agenda: the scene alone makes it worth offering.
    const quiet: PlacePanelView = { ...hall, actions: [], verbs: [], decisions_here: [] };
    const lectern = hotspotOffers(spot(quiet, "lectern"), quiet, ctx);
    expect(lectern.scenes.map((n) => n.arc)).toEqual([1]);
    expect(offersSomething(lectern)).toBe(true);
    expect(hotspotOffers(spot(union, "stewards_table"), union, ctx).scenes.map((n) => n.arc)).toEqual([2]);
    // Not where the agenda is not had.
    expect(hotspotOffers(spot(union, "tea_urn"), union, ctx).scenes).toEqual([]);
  });
});
