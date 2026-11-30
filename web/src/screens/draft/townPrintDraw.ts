// The town on a front page: one still frame of the street renderer (DEC-080)
// in the pixel-art pack (DEC-084), at noon, centred on the town hall, from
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

/** The cell to centre on: the town hall's front, else where a visitor starts. */
function centreCell(map: TownMap): number {
  const hall = map.buildings.find((b) => b.kind === "town_hall");
  return hall && hall.front >= 0 ? hall.front : map.start;
}

/** Draw the town `id` of the world `runSeed` into `canvas` (sized to its CSS box). */
export async function printTown(canvas: HTMLCanvasElement, runSeed: string, id: number): Promise<void> {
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
  const cell = centreCell(map);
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
}
