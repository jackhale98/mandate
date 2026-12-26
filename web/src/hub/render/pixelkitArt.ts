// The pixel-art tool's art behind `ArtProvider` (./art; PIXEL_ART_TOOL.md
// §3.5, §5.1; DEC-084), for the P0 spike. It reads a built pack (palette,
// tiles, props, lighting: made ahead of time) and composes characters and
// buildings on the device from the pack's parts and kit (D10), through the
// tool's small runtime. The renderer needs no changes.
//
// Where the tool plan (§5.1) and the renderer's interface differ, this adapts:
//   - side frames: the kit draws them facing right (style guide §6); the
//     renderer wants them facing left, so they are mirrored here;
//   - walk frames: the kit has 4, and the hub view (../hubView) feeds frames
//     1..walkFrames (one per 4 px walked); `walkFrames: 2` shows only the two
//     contact frames;
//   - idle frames (2, breathing) are not shown: the renderer has no idle clock;
//   - palette moods (D12): the renderer bakes static layers once and grades
//     everything with one multiply; in the "moods" look this provider repaints
//     its static canvases with the moment's mood palette (`setClock`, which
//     says when the caller must re-bake: `TownRenderer.crossFade()`), and
//     `grade()` returns only the people's gentler multiply;
//   - markers and icons are not in the tool plan: the placeholder draws them;
//   - layout v2 (round 4, DEC-090): `groundCell` draws each cell of a v2 map
//     with its neighbours in view (levels, shores, creek, rail, bridges)
//     through the pack's terrain painter, one painter per map; cells that look
//     as `ground` draws them use its tiles, and drawn cells that come out the
//     same share one frame. Plot states
//     arrive as building conditions; unknown terrain codes draw as grass and
//     unknown props as the placeholder's;
//   - diagonal streets (round 5, DEC-090 D5 amended): a map whose
//     `streetAxis` marks any cell diagonal is drawn through the painter too,
//     which draws its 45° staircases as smooth 45° roads, kerbs and markings;
//     an absent or all-orthogonal `streetAxis` changes nothing;
//   - street ends (round 6, DEC-090 D5 amended): a map that records
//     `streetEnds` is drawn through the painter too, which draws each end
//     (turning circle, hammerhead, bollards, plaza, field gate, railing) on
//     orthogonal and 45° streets; the `bollards`, `field_gate` and `railing`
//     props come from the pack (variant: the end's facing, +8 the second
//     look), and lit bollards cast their own small pool. A map without
//     `streetEnds` draws exactly as before.
//   - works sites (art round 8, DEC-099; `TownMap.works`): each works' look
//     at its stage (../render/worksArt) composed on its site by the kit
//     (`composeWorks`): its ground (tints and decals over the cells' own
//     drawing) as one image per site, its standing parts and workers as
//     depth-sorted images with their idle loops' frames, their lit layers
//     (a cabin's window, a lamp, a valve tower's window, a boat's wheelhouse)
//     and their shadows, and the plot building a works stands in for.
//   - pitches (the team; `TownMap.pitches`): each pitch's ground (the cells as
//     drawn, mown in stripes, its chalk markings: `composePitch`) as one image,
//     under everything that stands, as a works site's ground; its goals are
//     props (`pitch_goal`).
import { gradeAt, shadowBucket, shadowVector, sunAt, wrapMinutes } from "../dayCycle";
import type { TownMap } from "../townLayout";
import { lookFor } from "./worksArt";
import {
  buildFacade,
  composeCharacter,
  composePitch,
  composeWorks,
  faceLeft,
  groundTile,
  lookFromSeed,
  PLAYER_LOOK,
  TerrainPainter,
  tileOf,
  V1_NAMES,
  V2_NAMES,
  type ArtPack,
  type Facade,
  type FacadeSpec,
  type Pool,
  type ComposedPitch,
  type ComposedWorks,
} from "../../../../tools/pixelkit/art/mandate/pack";
import type { WorksKit } from "../../../../tools/pixelkit/art/mandate/worksCompose";
import { blank, rgbaTable, toRgba, type Indexed } from "../../../../tools/pixelkit/src/runtime";
import {
  buildingSpec,
  domCanvasFactory,
  groundCells,
  type AnimKey,
  type ArtProvider,
  type BuildingSpec,
  type BuiltBuilding,
  type CanvasFactory,
  type Facing,
  type FrameRef,
  type Grade,
  type Layer,
  type LightShape,
  type LookView,
  type MarkerKind,
  type Opening,
  type PropSprite,
  type TerrainKind,
  type WorksDraw,
} from "./art";
import { PlaceholderArt } from "./placeholderArt";

export type NightLook = "multiply" | "moods";

export interface PixelkitArtOptions {
  createCanvas?: CanvasFactory;
  /** D12: multiply grading only (default), or palette moods for the static layers. */
  night?: NightLook;
  /** Walk frames to show (default 4, the whole cycle; 2 shows only the contact frames). */
  walkFrames?: 2 | 4;
  /** Composed characters kept (least recently used go first; §3.5 budget: about 150). */
  maxCharacters?: number;
}

const T = 16;
const CW = 16;
const CH = 24;

/** A static image (ground, building, prop) painted into a canvas region, kept so moods can repaint it. */
interface StaticArt {
  img: Indexed;
  layer: Layer;
  x: number;
  y: number;
}

/** Packs small frames into shared pages. */
class Pages {
  private page: Layer | null = null;
  private x = 0;
  private y = 0;
  private row = 0;
  private readonly make: (w: number, h: number) => Layer;
  private readonly size: number;
  constructor(make: (w: number, h: number) => Layer, size = 512) {
    this.make = make;
    this.size = size;
  }
  alloc(w: number, h: number): { layer: Layer; x: number; y: number } {
    if (w > this.size || h > this.size) return { layer: this.make(w, h), x: 0, y: 0 };
    if (!this.page || this.x + w > this.size) {
      this.x = 0;
      this.y += this.row;
      this.row = 0;
    }
    if (!this.page || this.y + h > this.size) {
      this.page = this.make(this.size, this.size);
      this.x = 0;
      this.y = 0;
      this.row = 0;
    }
    const at = { layer: this.page, x: this.x, y: this.y };
    this.x += w;
    this.row = Math.max(this.row, h);
    return at;
  }
}

/** The kit's view of the renderer's building spec (the left neighbour's too). */
function facadeSpec(spec: BuildingSpec): FacadeSpec {
  const f: FacadeSpec = { kind: spec.kind, hood: spec.hood, w: spec.w, h: spec.h, doorX: spec.door.x, storeys: spec.storeys, visualSeed: spec.visualSeed, named: spec.named, home: spec.home, landmark: spec.landmark, conditions: spec.conditions };
  if (spec.headroom !== undefined) f.headroom = spec.headroom;
  if (spec.ends) f.ends = spec.ends;
  if (spec.left) f.left = facadeSpec(spec.left);
  if (spec.style) f.style = spec.style;
  return f;
}

/** A cheap content key for identical lit images (many windows share one). */
function imageKey(img: Indexed): string {
  let h = 0x811c9dc5;
  for (let i = 0; i < img.px.length; i++) h = Math.imul(h ^ (img.px[i] as number), 0x01000193);
  return `${img.w}x${img.h}:${(h >>> 0).toString(36)}`;
}

export class PixelkitArt implements ArtProvider {
  readonly tile = T;
  readonly outside: string;
  readonly walkFrames: number;
  /** Buildings rise up to 2 rows (32 px) above their roof row where nothing stands behind them (round 2). */
  readonly maxRoofRows = 3;
  /** Lit shop windows and doors light the pavement in front of them (round 2). */
  readonly windowLight: LightShape;
  readonly night: NightLook;
  readonly pack: ArtPack;
  private readonly make: CanvasFactory;
  private readonly placeholder: PlaceholderArt;
  private readonly maxCharacters: number;
  private readonly baseTable: Uint8Array;
  private table: Uint8Array;
  private moodStep = -1;
  private readonly statics: StaticArt[] = [];
  private readonly tilePages: Pages;
  private readonly glowPages: Pages;
  private readonly tiles = new Map<number, FrameRef>();
  /** Layout v2: a terrain painter and the frames of drawn cells, per map; drawn cells deduplicated by their pixels. */
  private readonly v2 = new WeakMap<TownMap, { painter: TerrainPainter; cells: Map<number, FrameRef> }>();
  private readonly v2Tiles = new Map<string, FrameRef>();
  private readonly glows = new Map<string, FrameRef>();
  private readonly props = new Map<string, PropSprite>();
  private readonly characters = new Map<string, Layer>();
  /** Works sites drawn per map (DEC-099), and the kit they are composed with. */
  private readonly worksDraws = new WeakMap<TownMap, WorksDraw>();
  private kit: WorksKit | null = null;
  /** Light pool frames per pool (the street lamp's, a lit bollard's). */
  private readonly pools = new Map<Pool, FrameRef>();
  /** Canvases made so far, and time spent composing (ms), for the HUD and tests. */
  made = 0;
  composeMs = { characters: 0, buildings: 0, terrain: 0, count: 0 };

  constructor(pack: ArtPack, options: PixelkitArtOptions = {}) {
    this.pack = pack;
    this.make = options.createCanvas ?? domCanvasFactory;
    this.night = options.night ?? "multiply";
    this.walkFrames = options.walkFrames ?? 4;
    this.maxCharacters = options.maxCharacters ?? 150;
    this.placeholder = new PlaceholderArt(options.createCanvas ? { createCanvas: options.createCanvas } : {});
    this.baseTable = rgbaTable(pack.palette.colors);
    this.table = this.baseTable;
    const grass = pack.palette.ramps.find((r) => r.name === "grass");
    this.outside = pack.palette.colors[grass ? (grass.steps[grass.anchorStep] as number) : 1] as string;
    const spill = pack.spill;
    this.windowLight = { rx: 2, ry: spill.depth, rz: 0, steps: spill.steps, bands: spill.colours, dither: true };
    this.tilePages = new Pages((w, h) => this.layer(w, h));
    this.glowPages = new Pages((w, h) => this.layer(w, h), 256);
  }

  private layer(w: number, h: number): Layer {
    this.made++;
    const l = this.make(w, h);
    l.ctx.imageSmoothingEnabled = false;
    return l;
  }

  /** Paint an indexed image into a canvas region (no-op on canvases without pixels, as in tests). */
  private paint(layer: Layer, img: Indexed, x: number, y: number, table: Uint8Array) {
    const id = layer.ctx.createImageData?.(img.w, img.h) as ImageData | undefined;
    if (!id || !id.data) return;
    toRgba(img, table, id.data);
    layer.ctx.putImageData(id, x, y);
  }

  private paintStatic(layer: Layer, img: Indexed, x: number, y: number) {
    this.statics.push({ img, layer, x, y });
    this.paint(layer, img, x, y, this.table);
  }

  // ------------------------------------------------------------------ the clock (palette moods)

  /**
   * Tell the provider the time of day. In the "moods" look, returns true when
   * the static layers' palette changed (the caller re-bakes: the renderer's
   * `crossFade()`, which re-bakes and fades from the old layers); always false in the "multiply" look.
   */
  setClock(minuteOfDay: number): boolean {
    if (this.night !== "moods") return false;
    const L = this.pack.lighting;
    const step = Math.floor(wrapMinutes(minuteOfDay) / L.stepMinutes) % L.entries.length;
    if (step === this.moodStep) return false;
    const prev = this.moodStep >= 0 ? L.entries[this.moodStep] : undefined;
    const next = L.entries[step];
    this.moodStep = step;
    if (!next) return false;
    if (prev && prev.moodPalette.every((c, i) => c === next.moodPalette[i])) return false;
    this.table = rgbaTable(next.moodPalette);
    for (const s of this.statics) this.paint(s.layer, s.img, s.x, s.y, this.table);
    return true;
  }

  // ------------------------------------------------------------------ grade

  grade(minuteOfDay: number): Grade {
    const L = this.pack.lighting;
    const n = L.entries.length;
    const m = wrapMinutes(minuteOfDay) / L.stepMinutes;
    const i = Math.floor(m) % n;
    const t = m - Math.floor(m);
    const a = L.entries[i];
    const b = L.entries[(i + 1) % n];
    const sun = sunAt(minuteOfDay);
    const v = shadowVector(shadowBucket(minuteOfDay));
    const shadow = { dx: v.dx, dy: v.dy, alpha: sun.shadowAlpha, color: L.shadowColor };
    if (!a || !b) {
      const g = gradeAt(minuteOfDay);
      return { mul: g.mul, glow: g.glow, glowAlpha: g.glowAlpha, sat: g.sat, shadow, emissive: g.lights, pool: g.lights };
    }
    const lerp = (x: number, y: number) => x + (y - x) * t;
    const rgb = (x: readonly number[], y: readonly number[]) => [lerp(x[0] as number, y[0] as number), lerp(x[1] as number, y[1] as number), lerp(x[2] as number, y[2] as number)] as const;
    const lights = lerp(a.lights, b.lights);
    if (this.night === "moods") {
      // The static layers carry the mood; the grade only darkens the people (and the shadows' strength stays).
      return { mul: rgb(a.spriteMul, b.spriteMul), glow: [255, 255, 255], glowAlpha: 0, sat: 1, shadow, emissive: lights, pool: lights };
    }
    return { mul: rgb(a.mul, b.mul), glow: rgb(a.glow, b.glow), glowAlpha: lerp(a.glowAlpha, b.glowAlpha), sat: lerp(a.sat, b.sat), shadow, emissive: lights, pool: lights };
  }

  // ------------------------------------------------------------------ ground

  ground(kind: TerrainKind, cornerMask: number, variant: number): FrameRef {
    const key = (kind << 16) | ((cornerMask & 255) << 3) | (variant & 7);
    const hit = this.tiles.get(key);
    if (hit) return hit;
    // v1 codes from the tile set; v2 codes drawn from the mask alone (flat, no connectors known); anything else as grass.
    const img = V2_NAMES[kind] !== undefined ? tileOf(this.pack.tiles, this.pack.terrain, kind, cornerMask & 255, variant & 7) : groundTile(this.pack.tiles, V1_NAMES[kind] ?? "grass", cornerMask, variant & 7);
    const { layer, x, y } = this.tilePages.alloc(T, T);
    this.paintStatic(layer, img, x, y);
    const f: FrameRef = { image: layer.canvas, x, y, w: T, h: T, ax: 0, ay: 0 };
    this.tiles.set(key, f);
    return f;
  }

  /**
   * The cell (x, y) drawn with the map around it (round 4). A cell the painter calls simple (it looks as
   * `ground` draws it) gets `ground`'s tile; other cells are drawn once, and identical drawings share a frame.
   */
  groundCell(map: TownMap, x: number, y: number, cornerMask: number, variant: number): FrameRef {
    const kind = (map.terrain[y * map.width + x] as number | undefined) ?? 0;
    let v2 = this.v2.get(map);
    if (x < 0 || y < 0 || x >= map.width || y >= map.height) return this.ground(kind, cornerMask, variant);
    if (!v2) {
      v2 = { painter: new TerrainPainter(this.pack.tiles, this.pack.terrain, map), cells: new Map() };
      this.v2.set(map, v2);
    }
    const i = y * map.width + x;
    const hit = v2.cells.get(i);
    if (hit) return hit;
    let f: FrameRef;
    if (v2.painter.simple(x, y)) f = this.ground(kind, cornerMask, variant);
    else {
      const t0 = performance.now();
      const img = v2.painter.draw(x, y, variant & 7);
      const key = imageKey(img);
      const shared = this.v2Tiles.get(key);
      if (shared) f = shared;
      else {
        const at = this.tilePages.alloc(T, T);
        this.paintStatic(at.layer, img, at.x, at.y);
        f = { image: at.layer.canvas, x: at.x, y: at.y, w: T, h: T, ax: 0, ay: 0 };
        this.v2Tiles.set(key, f);
      }
      this.composeMs.terrain += performance.now() - t0;
    }
    v2.cells.set(i, f);
    return f;
  }

  /** A cell's ground as `groundCell` draws it, as an indexed image. */
  private cellImage(map: TownMap, x: number, y: number, mask: number, variant: number): Indexed {
    let v2 = this.v2.get(map);
    if (!v2) {
      v2 = { painter: new TerrainPainter(this.pack.tiles, this.pack.terrain, map), cells: new Map() };
      this.v2.set(map, v2);
    }
    const kind = (map.terrain[y * map.width + x] as number | undefined) ?? 0;
    if (!v2.painter.simple(x, y)) return v2.painter.draw(x, y, variant & 7);
    return V2_NAMES[kind] !== undefined ? tileOf(this.pack.tiles, this.pack.terrain, kind, mask & 255, variant & 7) : groundTile(this.pack.tiles, V1_NAMES[kind] ?? "grass", mask, variant & 7);
  }

  // ------------------------------------------------------------------ works sites (DEC-099)

  /** The map's works sites, composed by the kit at their stages, and its pitches' ground (once per map). */
  works(map: TownMap): WorksDraw {
    const hit = this.worksDraws.get(map);
    if (hit) return hit;
    const out: WorksDraw = { ground: [], sprites: [], hides: [] };
    for (const p of map.pitches ?? []) {
      const g = this.worksGround(map, composePitch(p, this.pack.palette), groundCells(map));
      if (g) out.ground.push(g);
    }
    const kit = (this.kit ??= { palette: this.pack.palette, lightness: this.pack.lightness, props: this.pack.props, parts: this.pack.works.parts });
    let cells: { mask: Uint8Array; variant: Uint8Array } | null = null;
    for (const w of map.works ?? []) {
      const look = lookFor(w);
      if (!look) continue;
      const b = w.plot !== null ? map.buildings[w.plot] : undefined;
      let site = w.site;
      if (b) {
        // A plot's works rises as its own kind (a community centre); a place's keeps its building.
        const spec = buildingSpec(map, b);
        site = { ...site, building: facadeSpec(w.keeps ? spec : { ...spec, kind: w.kind, conditions: [], named: false, home: false, left: null }) };
      }
      const c: ComposedWorks = composeWorks(look, site, kit, w.seed);
      if (c.replaces && b && !w.keeps) out.hides.push(b.index);
      if (c.tints.length || c.decals.length) {
        cells ??= groundCells(map);
        const g = this.worksGround(map, c, cells);
        if (g) out.ground.push(g);
      }
      for (const sp of c.sprites) {
        if (!sp.frames[0]) continue;
        const frames = sp.frames.map((img) => {
          const layer = this.layer(img.w, img.h);
          this.paintStatic(layer, img, 0, 0);
          return { image: layer.canvas, x: 0, y: 0, w: img.w, h: img.h, ax: 0, ay: 0 };
        });
        const s: WorksDraw["sprites"][number] = { frame: frames[0] as FrameRef, x: sp.x, y: sp.y, base: sp.base };
        if (frames.length > 1) s.frames = frames;
        if (sp.emissive.some((e) => e)) s.lights = sp.emissive.map((e) => (e ? this.glow(e) : null));
        if (sp.shadow) {
          // The kit's box is from the part's foot; the renderer's footprint is from the sprite's anchor (its top-left).
          const [x0, y0, x1, y1] = sp.shadow.box;
          const dx = sp.shadow.ox - sp.x;
          const dy = sp.shadow.oy - sp.y;
          s.shadow = {
            footprint: [
              [x0 + dx, y0 + dy],
              [x1 + dx, y0 + dy],
              [x1 + dx, y1 + dy],
              [x0 + dx, y1 + dy],
            ],
            height: sp.shadow.height,
          };
        }
        out.sprites.push(s);
      }
      for (const p of c.people) {
        const img = composeCharacter(p.look, this.pack.palette, this.pack.lightness).frames[0]?.[0];
        if (!img) continue;
        const layer = this.layer(img.w, img.h);
        this.paintStatic(layer, img, 0, 0);
        out.sprites.push({ frame: { image: layer.canvas, x: 0, y: 0, w: img.w, h: img.h, ax: 7, ay: CH - 1 }, x: p.x, y: p.y, base: p.y });
      }
    }
    this.worksDraws.set(map, out);
    return out;
  }

  /** A site's ground: the cells it touches as drawn, with its tints and decals over them, as one image. */
  private worksGround(map: TownMap, c: ComposedWorks | ComposedPitch, cells: { mask: Uint8Array; variant: Uint8Array }): WorksDraw["ground"][number] | null {
    let x0 = Infinity;
    let y0 = Infinity;
    let x1 = -Infinity;
    let y1 = -Infinity;
    const grow = (x: number, y: number, w: number, h: number) => {
      x0 = Math.min(x0, x);
      y0 = Math.min(y0, y);
      x1 = Math.max(x1, x + w);
      y1 = Math.max(y1, y + h);
    };
    for (const t of c.tints) grow(t.x, t.y, t.w, t.h);
    for (const d of c.decals) grow(d.x, d.y, d.img.w, d.img.h);
    const cx0 = Math.max(0, Math.floor(x0 / T));
    const cy0 = Math.max(0, Math.floor(y0 / T));
    const cx1 = Math.min(map.width, Math.ceil(x1 / T));
    const cy1 = Math.min(map.height, Math.ceil(y1 / T));
    if (cx1 <= cx0 || cy1 <= cy0) return null;
    const X0 = cx0 * T;
    const Y0 = cy0 * T;
    const img = blank((cx1 - cx0) * T, (cy1 - cy0) * T);
    for (let y = cy0; y < cy1; y++)
      for (let x = cx0; x < cx1; x++) {
        const i = y * map.width + x;
        const cell = this.cellImage(map, x, y, cells.mask[i] as number, cells.variant[i] as number);
        for (let yy = 0; yy < T; yy++) for (let xx = 0; xx < T; xx++) img.px[((y - cy0) * T + yy) * img.w + (x - cx0) * T + xx] = cell.px[yy * cell.w + xx] as number;
      }
    const inside = (X: number, Y: number) => X >= 0 && Y >= 0 && X < img.w && Y < img.h;
    for (const t of c.tints)
      for (let y = 0; y < t.h; y++)
        for (let x = 0; x < t.w; x++) {
          if (!t.mask[y * t.w + x]) continue;
          const X = t.x + x - X0;
          const Y = t.y + y - Y0;
          if (inside(X, Y)) img.px[Y * img.w + X] = t.table[img.px[Y * img.w + X] as number] as number;
        }
    for (const d of c.decals)
      for (let y = 0; y < d.img.h; y++)
        for (let x = 0; x < d.img.w; x++) {
          const v = d.img.px[y * d.img.w + x] as number;
          if (!v) continue;
          const X = d.x + x - X0;
          const Y = d.y + y - Y0;
          if (!inside(X, Y) || (d.onlyOn && !d.onlyOn.has(img.px[Y * img.w + X] as number))) continue;
          img.px[Y * img.w + X] = v;
        }
    const layer = this.layer(img.w, img.h);
    this.paintStatic(layer, img, 0, 0);
    return { frame: { image: layer.canvas, x: 0, y: 0, w: img.w, h: img.h, ax: 0, ay: 0 }, x: X0, y: Y0 };
  }

  // ------------------------------------------------------------------ buildings

  building(spec: BuildingSpec): BuiltBuilding {
    const t0 = performance.now();
    const f: Facade = buildFacade(facadeSpec(spec), this.pack.palette);
    const layer = this.layer(f.albedo.w, f.albedo.h);
    this.paintStatic(layer, f.albedo, 0, 0);
    const open = (o: Facade["windows"][number]): Opening => ({ x: o.x, y: o.y, w: o.w, h: o.h, emissive: o.emissive ? this.glow(o.emissive) : null, use: o.use });
    this.composeMs.buildings += performance.now() - t0;
    return {
      albedo: { image: layer.canvas, x: 0, y: 0, w: f.albedo.w, h: f.albedo.h, ax: 0, ay: f.ay },
      windows: f.windows.map(open),
      doors: f.doors.map(open),
      shadow: f.shadow,
      shadows: f.shadows,
      receivers: f.receivers,
    };
  }

  /** A lit image, shared between identical windows (anchor: the opening's top-left). Never mood-remapped: lights stay bright. */
  private glow(img: Indexed): FrameRef {
    const key = imageKey(img);
    const hit = this.glows.get(key);
    if (hit) return hit;
    const { layer, x, y } = this.glowPages.alloc(img.w, img.h);
    this.paint(layer, img, x, y, this.baseTable);
    const f: FrameRef = { image: layer.canvas, x, y, w: img.w, h: img.h, ax: 0, ay: 0 };
    this.glows.set(key, f);
    return f;
  }

  // ------------------------------------------------------------------ props

  prop(key: string, variant: number): PropSprite {
    const list = this.pack.props[key];
    if (!list || list.length === 0) return this.placeholder.prop(key, variant);
    const v = variant % list.length;
    const k = `${key}:${v}`;
    const hit = this.props.get(k);
    if (hit) return hit;
    const p = list[v] as (typeof list)[number];
    const layer = this.layer(p.albedo.w, p.albedo.h);
    this.paintStatic(layer, p.albedo, 0, 0);
    const sprite: PropSprite = { albedo: { image: layer.canvas, x: 0, y: 0, w: p.albedo.w, h: p.albedo.h, ax: p.ax, ay: p.ay } };
    if (p.emissive) {
      const e = this.layer(p.emissive.w, p.emissive.h);
      this.paint(e, p.emissive, 0, 0, this.baseTable);
      sprite.emissive = { image: e.canvas, x: 0, y: 0, w: p.emissive.w, h: p.emissive.h, ax: p.ax, ay: p.ay };
      const pool = p.pool ?? this.pack.pool;
      sprite.pool = { frame: this.lightPool(pool), x: T / 2, y: T - 2, light: this.lampShape(pool) };
    }
    if (p.shadow) sprite.shadow = p.shadow;
    this.props.set(k, sprite);
    return sprite;
  }

  /** A lamp's pool as a shape the renderer fits to the town (round 2: clipped to the ground, splashed up walls). */
  private lampShape(pool: Pool): LightShape {
    const c = (i: number) => (pool.colours[i] ?? [0, 0, 0, 0]) as readonly [number, number, number, number];
    return { rx: pool.w / 2, ry: pool.h / 2, rz: pool.rz, steps: pool.steps, bands: [c(4), c(3), c(2), c(1)], dither: true };
  }

  private lightPool(pool: Pool): FrameRef {
    const hit = this.pools.get(pool);
    if (hit) return hit;
    const layer = this.layer(pool.w, pool.h);
    const id = layer.ctx.createImageData?.(pool.w, pool.h) as ImageData | undefined;
    if (id && id.data) {
      for (let i = 0; i < pool.bands.length; i++) {
        const c = pool.colours[pool.bands[i] as number];
        if (!c) continue;
        id.data[i * 4] = c[0];
        id.data[i * 4 + 1] = c[1];
        id.data[i * 4 + 2] = c[2];
        id.data[i * 4 + 3] = Math.round(c[3] * 255);
      }
      layer.ctx.putImageData(id, 0, 0);
    }
    const f: FrameRef = { image: layer.canvas, x: 0, y: 0, w: pool.w, h: pool.h, ax: pool.w / 2, ay: pool.h / 2 };
    this.pools.set(pool, f);
    return f;
  }

  // ------------------------------------------------------------------ characters

  character(look: LookView, anim: AnimKey, facing: Facing, frame: number): FrameRef {
    const key = look.player ? "player" : String(look.seed >>> 0);
    let sheet = this.characters.get(key);
    if (sheet) {
      // Least recently used goes first: re-insert on use.
      this.characters.delete(key);
      this.characters.set(key, sheet);
    } else {
      const t0 = performance.now();
      const c = composeCharacter(look.player ? PLAYER_LOOK : lookFromSeed(look.seed >>> 0), this.pack.palette, this.pack.lightness);
      sheet = this.layer(CW * 18, CH);
      c.frames.forEach((row, fi) => row.forEach((img, k) => this.paint(sheet as Layer, fi === 2 ? faceLeft(img) : img, (fi * 6 + k) * CW, 0, this.baseTable)));
      this.characters.set(key, sheet);
      this.composeMs.characters += performance.now() - t0;
      this.composeMs.count++;
      while (this.characters.size > this.maxCharacters) {
        const oldest = this.characters.keys().next().value as string;
        const l = this.characters.get(oldest);
        if (l) {
          l.canvas.width = 0;
          l.canvas.height = 0;
        }
        this.characters.delete(oldest);
      }
    }
    // Frames per facing: idle 0..1, walk 2..5 (contact, passing, contact, passing).
    let f = 0;
    if (anim === "walk" && frame > 0) f = this.walkFrames === 2 ? (frame % 2 === 1 ? 2 : 4) : 2 + ((frame - 1) % 4);
    const col = (facing === "down" ? 0 : facing === "up" ? 1 : 2) * 6 + f;
    return { image: sheet.canvas, x: col * CW, y: 0, w: CW, h: CH, ax: 7, ay: CH - 1 };
  }

  // ------------------------------------------------------------------ not in the tool plan: the placeholder's

  icon(key: string): string {
    return this.placeholder.icon(key);
  }

  iconSprite(): string {
    return this.placeholder.iconSprite();
  }

  marker(kind: MarkerKind): FrameRef {
    return this.placeholder.marker(kind);
  }
}
