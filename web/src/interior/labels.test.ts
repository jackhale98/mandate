import { describe, expect, it } from "vitest";
import { ANCHOR, composeInterior, interiorSeed, paletteData } from "../../../tools/pixelkit/art/mandate/pack";
import { RECIPES } from "../../../tools/pixelkit/art/mandate/interiorsContent";
import { recipeFor } from "../../../tools/pixelkit/art/mandate/interiorsRecipes";
import { castRoom } from "./cast";
import { roomZoom } from "./scale";
import { iconDrop, iconKind, ICONS, iconSizes, layoutLabels, NAME_REACH, overlaps, tilesApart, type Box, type PersonLabel, type SpotLabel } from "./labels";
import { retargetHotspots } from "./seat";

// The party office with a dozen people in it, laid out on a 390 px phone at one, two and three device pixels
// per CSS px (the room drawn at ./scale's zoom, its icons at their size for it, as ./interiorView does):
// names and hotspot markers both legible (M6 checklist, "Interiors: crowded rooms on a phone").
const { palette, lightness } = paletteData();
const recipe = recipeFor(RECIPES, "interior.party_office");
if (!recipe) throw new Error("party office");
const room = composeInterior(recipe, interiorSeed(7, 4), palette, lightness);
const hotspots = retargetHotspots(room, room.hotspots);
const NAMES: Record<string, string> = { chairs_desk: "The chair's desk", canvass_map: "The canvass map", accounts: "The accounts" };
// Every third has something for the player (the "!"); the rest show the plain dot.
const MARKER = (i: number) => (i % 3 === 0 ? "news" : "talk");
const ROLES = ["Park keeper", "Pastor", "Software engineer", "Principal", "Dean", "Plant manager", "Zeno Larkby", "Pastor", "Nurse", "Bus driver", "Store owner", "Retired teacher"];
// A tag's size in CSS px: the marker, the gap, the name at about 6.5 px a letter, the padding.
const tagSize = (text: string) => ({ w: Math.round(24 + text.length * 6.5), h: 18 });
const WIDTH = 390;
/** The stage's height on a 390 × 844 phone (between the where-you-are label and the List/Leave bar). */
const HEIGHT = 680;
const F = room.floor;

const cast = castRoom(
  room,
  recipe,
  ROLES.map((_, i) => ({ key: `c${i}`, hereAs: i === 0 ? "presiding" : "visitor" })),
  { fullStaff: true },
).filter((p) => !p.extra);

function layout(dpr: number, player: { x: number; y: number }, near: string | null = null, approach: string | null = null) {
  const zoom = roomZoom({ w: WIDTH * dpr, h: HEIGHT * dpr }, room, dpr, room.floor.x) / dpr;
  const icons = iconSizes(zoom);
  const drop = iconDrop(zoom);
  const ox = (WIDTH - room.w * zoom) / 2;
  const screen = (px: number, py: number) => ({ x: ox + px * zoom, y: 120 + py * zoom });
  const door = screen(F.x + room.door.x * 16 + 8, F.y + room.rows * 16);
  const doorSize = tagSize("Out");
  const fixed: Box[] = [{ x: door.x - doorSize.w / 2, y: door.y, w: doorSize.w, h: doorSize.h }];
  const spots: SpotLabel[] = hotspots.map((h) => {
    const s = screen(F.x + (h.x + h.w / 2) * 16, F.y + h.y * 16 + (h.y === 0 ? -6 : 2));
    return { id: h.id, x: s.x, y: s.y, size: tagSize(NAMES[h.id] ?? h.id) };
  });
  const people: PersonLabel[] = cast.map((p, i) => {
    const s = screen(F.x + p.x * 16 + 8, F.y + p.y * 16 + 14 - ANCHOR.y - (p.pose === "sit" ? 4 : 0) - 2);
    const dist = tilesApart(player, p);
    const name = tagSize(ROLES[i] ?? "");
    return { key: p.key, x: s.x, y: s.y, name, icon: icons[iconKind(MARKER(i))], drop, near: p.key === near, approached: p.key === approach, named: p.key === near || p.key === approach || dist <= NAME_REACH, dist, below: screen(0, F.y + p.y * 16 + 16).y + name.h };
  });
  return { fixed, spots, people, icons, out: layoutLabels(WIDTH, fixed, spots, people) };
}

/** Every label shown, as a box, with what it is. */
function shown(l: ReturnType<typeof layout>) {
  const boxes: { what: string; name: boolean; box: Box }[] = l.fixed.map((box) => ({ what: "door", name: true, box }));
  for (const [id, p] of l.out.spots) boxes.push({ what: `spot ${id}`, name: true, box: p.box });
  for (const [key, p] of l.out.people) if (p.mode !== "hidden") boxes.push({ what: `${p.mode} ${key}`, name: p.mode === "name", box: p.box });
  return boxes;
}

describe("someone's icon", () => {
  it('is the "!" only for someone with something for the player, a plain dot for anyone else', () => {
    expect(iconKind("news")).toBe("alert");
    expect(iconKind("talk")).toBe("dot");
    expect(iconKind(undefined)).toBe("dot");
  });

  it('differs in shape, not only colour: the dot is round and smaller than the "!" bubble each way', () => {
    expect(ICONS.dot.w).toBe(ICONS.dot.h);
    expect(ICONS.dot.w).toBeLessThan(ICONS.alert.w);
    expect(ICONS.dot.h).toBeLessThan(ICONS.alert.h);
    expect(ICONS.alert.w).not.toBe(ICONS.alert.h);
  });

  it('is laid out at its own size: the dot for most of a crowded room, the "!" for those with something', () => {
    const l = layout(3, room.door);
    const icons = l.people.flatMap((p, i) => {
      const at = l.out.people.get(p.key);
      return at?.mode === "icon" ? [{ marker: MARKER(i), size: [at.box.w, at.box.h] }] : [];
    });
    const dots = icons.filter((x) => x.marker === "talk");
    const alerts = icons.filter((x) => x.marker === "news");
    for (const d of dots) expect(d.size).toEqual([l.icons.dot.w, l.icons.dot.h]);
    for (const a of alerts) expect(a.size).toEqual([l.icons.alert.w, l.icons.alert.h]);
    expect(dots.length).toBeGreaterThan(alerts.length);
    expect(alerts.length).toBeGreaterThan(0);
  });
});

describe("a crowded room's labels on a phone (the party office, a dozen people)", () => {
  it("has a dozen people and its three hotspots", () => {
    expect(cast.length).toBeGreaterThanOrEqual(12);
    expect(hotspots.map((h) => h.id)).toEqual(expect.arrayContaining(["chairs_desk", "canvass_map", "accounts"]));
  });

  for (const dpr of [1, 2, 3]) {
    for (const [what, player] of [
      ["from the door", room.door],
      ["in the middle of the room", { x: Math.floor(room.cols / 2), y: Math.floor(room.rows / 2) }],
    ] as const) {
      it(`names every hotspot, and nothing lies over a name (${what}, ${dpr}×)`, () => {
        const l = layout(dpr, player);
        expect([...l.out.spots.keys()].sort()).toEqual(hotspots.map((h) => h.id).sort());
        const boxes = shown(l);
        for (const a of boxes) {
          for (const b of boxes) {
            if (a === b || !(a.name || b.name)) continue;
            expect(overlaps(a.box, b.box), `${a.what} over ${b.what}`).toBe(false);
          }
        }
        // Icons do not overlap one another either.
        const icons = boxes.filter((b) => b.what.startsWith("icon"));
        for (const a of icons) for (const b of icons) if (a !== b) expect(overlaps(a.box, b.box), `${a.what} over ${b.what}`).toBe(false);
      });

      it(`shows names only near the player, an icon for everyone else (${what}, ${dpr}×)`, () => {
        const l = layout(dpr, player);
        for (const p of l.people) {
          const at = l.out.people.get(p.key);
          if (p.dist > NAME_REACH) expect(at?.mode, p.key).not.toBe("name");
          if (at?.mode === "icon") expect([at.box.w, at.box.h]).toEqual([p.icon.w, p.icon.h]);
        }
        // Someone within reach is named (one whose name would lie over a hotspot's shows the icon).
        const reach = l.people.filter((p) => p.dist <= NAME_REACH);
        if (reach.length > 0) expect(reach.some((p) => l.out.people.get(p.key)?.mode === "name")).toBe(true);
        const hidden = [...l.out.people.entries()].filter(([, p]) => p.mode === "hidden").map(([k]) => k);
        // At a phone's usual two or three device pixels per CSS px everyone has a label; at one, nearly everyone.
        expect(hidden.length, `no room for ${hidden.join(", ")}`).toBeLessThanOrEqual(dpr === 1 ? 3 : 0);
      });
    }
  }

  it("names whoever the player stands by, and whoever they walk up to anywhere", () => {
    const someone = cast.find((p) => p.y > 2) ?? cast[0];
    if (!someone) throw new Error("no one");
    const beside = { x: someone.x, y: someone.y + 1 };
    expect(layout(3, beside, someone.key).out.people.get(someone.key)?.mode).toBe("name");
    const far = cast.reduce((a, b) => (tilesApart(room.door, b) > tilesApart(room.door, a) ? b : a));
    expect(layout(3, room.door).out.people.get(far.key)?.mode).not.toBe("name");
    expect(layout(3, room.door, null, far.key).out.people.get(far.key)?.mode).toBe("name");
  });

  it("lifts a name clear of a hotspot's name rather than lay it over it", () => {
    const spot: SpotLabel = { id: "accounts", x: 200, y: 100, size: { w: 90, h: 18 } };
    const p: PersonLabel = { key: "c1", x: 200, y: 104, name: { w: 80, h: 18 }, icon: ICONS.dot, near: true, named: true, dist: 1 };
    const out = layoutLabels(WIDTH, [], [spot], [p]);
    const name = out.people.get("c1");
    const at = out.spots.get("accounts");
    if (name?.mode !== "name" || !at) throw new Error("not placed");
    expect(overlaps(name.box, at.box)).toBe(false);
    expect(name.y).toBeLessThan(p.y);
  });
});
