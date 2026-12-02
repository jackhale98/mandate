// The town on a front page: one still frame of the street renderer (DEC-080)
// in the pixel-art pack (DEC-084), at noon, centred on where the story is (the
// building itself, else a street; else the town hall), from
// the town's real generated layout (layout v2, dressed for this month: the
// same pipeline the walkable town draws). Loaded on demand, like the street.
// Presentation only: the engine's views say what the town contains.
import { dressedAnyTown } from "../../hub/gameTown";
import { PixelkitArt } from "../../hub/render/pixelkitArt";
import { TownRenderer } from "../../hub/render/townRenderer";
import { artPack } from "../../hub/townWorkerClient";
import { ROOF_ROWS, type TownBuilding, type TownMap } from "../../hub/townLayout";

/** CSS px per art px: a few streets of the centre in a paper's column. */
export const PRINT_ZOOM = 1;
const NOON = 12 * 60;

/** Where the story is, by the engine's ids (the opening's `picture`). */
export type PrintFocus = { kind: "place"; id: number } | { kind: "hood"; id: number } | { kind: "plot"; id: number } | null;

/** The plots a neighbourhood's story is most likely about: building, set aside, boarded. */
const PLOT_WORDS: ReadonlySet<string> = new Set(["construction", "reserved", "boarded", "derelict"]);

/**
 * A plot that could be built on, best first (the engine models no plot: a
 * story about one, flats planned for a plot, pictures the likeliest): land
 * set aside, a site, a derelict house, a boarded one, then any ordinary plot.
 */
const BUILDABLE: readonly (string | undefined)[] = ["reserved", "construction", "derelict", "boarded"];

function buildable(map: TownMap, district: number): TownBuilding | undefined {
  const plots = map.buildings.filter((x) => x.district === district && x.front >= 0 && x.place === null && !x.landmark && !x.home);
  for (const st of BUILDABLE) {
    const b = plots.find((x) => x.state === st);
    if (b) return b;
  }
  return plots[0];
}

/** The building the picture shows and its door's front cell, or a street cell; whether it is the story's own spot. */
type Focus = { building: TownBuilding | null; cell: number; pictured: boolean };

function focusOf(map: TownMap, focus: PrintFocus): Focus {
  if (focus?.kind === "place") {
    const b = map.buildings.find((x) => x.place === focus.id && x.front >= 0);
    if (b) return { building: b, cell: b.front, pictured: true };
  } else if (focus?.kind === "plot") {
    const d = map.districts.find((x) => x.id === focus.id);
    if (d) {
      const plot = buildable(map, d.index);
      if (plot) return { building: plot, cell: plot.front, pictured: true };
      if (d.street >= 0) return { building: null, cell: d.street, pictured: true };
    }
  } else if (focus?.kind === "hood") {
    const d = map.districts.find((x) => x.id === focus.id);
    if (d) {
      // A sinkhole in it: the hole is the story (the dress pass puts its cue on its road spot).
      const hole = map.props.find((p) => p.scar === focus.id);
      if (hole) return { building: null, cell: hole.y * map.width + hole.x, pictured: true };
      const plot = map.buildings.find((x) => x.district === d.index && x.front >= 0 && x.state !== undefined && PLOT_WORDS.has(x.state));
      if (plot) return { building: plot, cell: plot.front, pictured: true };
      if (d.street >= 0) return { building: null, cell: d.street, pictured: true };
    }
  }
  const hall = map.buildings.find((b) => b.kind === "town_hall" && b.front >= 0);
  return hall ? { building: hall, cell: hall.front, pictured: false } : { building: null, cell: map.start, pictured: false };
}

/**
 * The cell the story is reached at: the story's place at its door; else in
 * its neighbourhood, a sinkhole's hole, else a plot being built on or boarded
 * up, else its streets;
 * else (or when the layout has no such building) the town hall's front,
 * else where a visitor starts. `pictured` says whether the story's own
 * spot was found.
 */
export function focusCell(map: TownMap, focus: PrintFocus): { cell: number; pictured: boolean } {
  const f = focusOf(map, focus);
  return { cell: f.cell, pictured: f.pictured };
}

/**
 * Where the camera looks, in tiles (fractional): the middle of the
 * building the picture shows (its footprint with the roof row drawn above
 * it), so the building, not the pavement before its door, is in the middle
 * of the picture; a street (a neighbourhood with no plot to show, or where
 * a visitor starts) at the middle of its cell.
 */
export function focusPoint(map: TownMap, focus: PrintFocus): { x: number; y: number; pictured: boolean } {
  const f = focusOf(map, focus);
  const b = f.building;
  if (b) return { x: b.x + b.w / 2, y: b.y - ROOF_ROWS + (b.h + ROOF_ROWS) / 2, pictured: f.pictured };
  return { x: (f.cell % map.width) + 0.5, y: Math.floor(f.cell / map.width) + 0.5, pictured: f.pictured };
}

/**
 * Draw the town `id` of the world `runSeed` into `canvas` (sized to its CSS
 * box), centred on `focus`. Resolves whether the story's own spot is shown
 * (else the centre is, and the caption says so).
 */
export async function printTown(canvas: HTMLCanvasElement, runSeed: string, id: number, focus: PrintFocus = null): Promise<boolean> {
  const [map, pack] = await Promise.all([dressedAnyTown(runSeed, id), artPack()]);
  const art = new PixelkitArt(pack, { night: "moods" });
  art.setClock(NOON);
  const dpr = Math.max(1, Math.round(window.devicePixelRatio || 1));
  const rect = canvas.getBoundingClientRect();
  const w = Math.max(1, Math.round(rect.width * dpr));
  const h = Math.max(1, Math.round(rect.height * dpr));
  canvas.width = w;
  canvas.height = h;
  const ctx = canvas.getContext("2d");
  if (!ctx) throw new Error("no 2d context");
  ctx.imageSmoothingEnabled = false;
  const r = new TownRenderer(ctx, map, art, { reducedMotion: true });
  const { x, y, pictured } = focusPoint(map, focus);
  const T = art.tile;
  r.draw({
    width: w,
    height: h,
    camX: x * T,
    camY: y * T,
    zoom: PRINT_ZOOM * dpr,
    minutes: NOON,
    walkers: [],
    player: null,
    target: null,
    time: 0,
  });
  return pictured;
}
