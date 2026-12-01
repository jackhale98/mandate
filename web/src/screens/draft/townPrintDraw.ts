// The town on a front page: one still frame of the street renderer (DEC-080)
// in the pixel-art pack (DEC-084), at noon, centred on where the story is (else the town hall), from
// the town's real generated layout (layout v2, dressed for this month: the
// same pipeline the walkable town draws). Loaded on demand, like the street.
// Presentation only: the engine's views say what the town contains.
import { dressedAnyTown } from "../../hub/gameTown";
import { PixelkitArt } from "../../hub/render/pixelkitArt";
import { TownRenderer } from "../../hub/render/townRenderer";
import { artPack } from "../../hub/townWorkerClient";
import type { TownMap } from "../../hub/townLayout";

/** CSS px per art px: a few streets of the centre in a paper's column. */
export const PRINT_ZOOM = 1;
const NOON = 12 * 60;

/** Where the story is, by the engine's ids (the opening's `picture`). */
export type PrintFocus = { kind: "place"; id: number } | { kind: "hood"; id: number } | null;

/** The plots a neighbourhood's story is most likely about: building, set aside, boarded. */
const PLOT_WORDS: ReadonlySet<string> = new Set(["construction", "reserved", "boarded", "derelict"]);

/**
 * The cell to centre on: the story's place at its door; else in its
 * neighbourhood, a plot being built on or boarded up, else its streets;
 * else (or when the layout has no such building) the town hall's front,
 * else where a visitor starts. `pictured` says whether the story's own
 * spot was found.
 */
export function focusCell(map: TownMap, focus: PrintFocus): { cell: number; pictured: boolean } {
  if (focus?.kind === "place") {
    const b = map.buildings.find((x) => x.place === focus.id && x.front >= 0);
    if (b) return { cell: b.front, pictured: true };
  } else if (focus?.kind === "hood") {
    const d = map.districts.find((x) => x.id === focus.id);
    if (d) {
      const plot = map.buildings.find((x) => x.district === d.index && x.front >= 0 && x.state !== undefined && PLOT_WORDS.has(x.state));
      if (plot) return { cell: plot.front, pictured: true };
      if (d.street >= 0) return { cell: d.street, pictured: true };
    }
  }
  const hall = map.buildings.find((b) => b.kind === "town_hall");
  return { cell: hall && hall.front >= 0 ? hall.front : map.start, pictured: false };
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
  const { cell, pictured } = focusCell(map, focus);
  const T = art.tile;
  r.draw({
    width: w,
    height: h,
    camX: ((cell % map.width) + 0.5) * T,
    camY: (Math.floor(cell / map.width) + 0.5) * T,
    zoom: PRINT_ZOOM * dpr,
    minutes: NOON,
    walkers: [],
    player: null,
    target: null,
    time: 0,
  });
  return pictured;
}
