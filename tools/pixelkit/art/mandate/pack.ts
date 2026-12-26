// Mandate's art pack for the P0 spike. `buildPack()` runs ahead of time (the
// CLI, or the spike's Vite build) and gives plain data: the frozen palette and
// its lightness, the tiles (autotile templates, fills, decals), the props, the
// lamp's light pool and the day's lighting. Characters and buildings are
// composed on the device (D10) from the parts and the kit, by the functions
// re-exported at the bottom; they read only the pack's palette.
import { hexToRgb, lightness } from "../../src/core/color";
import { paletteLightness } from "../../src/core/compose";
import type { Palette } from "../../src/core/palette";
import { INTERIOR_COMPOSER_VERSION } from "./interiors";
import { PARTS as INTERIOR_PARTS, SURFACES as INTERIOR_SURFACES } from "./interiorsParts";
import { buildLighting, type Lighting } from "./lighting";
import { buildMandatePalette } from "./palette";
import { buildProps, lampPool, windowSpill, type BuiltProp, type Pool, type Spill } from "./props";
import { buildTerrain, type TerrainSet } from "./terrain";
import { buildTiles, type TileSet } from "./tiles";
import { WORKS_KINDS, WORKS_PHASES, WORKS_RULES_VERSION } from "./works";
import { buildWorksParts, type WorksSprite } from "./worksParts";

/** Bump when any drawing or rule changes what an existing look or building looks like (§3.5 rule 8). */
export const PACK_VERSION = "mandate-p0.10";

export interface ArtPack {
  version: string;
  palette: Palette;
  /** Oklab lightness ×1000 per colour, frozen (the runtime does no colour maths). */
  lightness: number[];
  tiles: TileSet;
  /** Layout v2 terrain (round 4; diagonal streets, round 5; street ends, round 6): shore templates, v2 grounds, the legend and step tables the painter draws with. */
  terrain: TerrainSet;
  props: Record<string, BuiltProp[]>;
  pool: Pool;
  /** Light from lit shop windows onto the pavement (round 2). */
  spill: Spill;
  lighting: Lighting;
  /**
   * Interiors (art round 7, DEC-088): what the part kit holds. Rooms are
   * composed on the device (D10) by `composeInterior` from a recipe (content:
   * `content/base/interiors.jsonc`, DEC-098 §4) and a keyed seed; the parts
   * are code, as the character and building kits are.
   */
  interiors: { composer: number; parts: Record<string, string>; surfaces: Record<string, string> };
  /**
   * Works you can see (art round 8, DEC-099): the dress rules' version, the
   * kinds and phases, and the kit's drawn parts (built ahead of time like
   * props). Looks come from `worksLook`; sites are drawn on the device by
   * `composeWorks` (deck states, runs of fence and wall, frames and marks).
   */
  works: { rules: number; kinds: readonly string[]; phases: readonly string[]; parts: Record<string, WorksSprite> };
}

export interface PaletteData {
  palette: Palette;
  lightness: number[];
}

let cached: PaletteData | null = null;
export function paletteData(): PaletteData {
  if (cached) return cached;
  const palette = buildMandatePalette();
  cached = { palette, lightness: paletteLightness(palette, (h) => lightness(hexToRgb(h))) };
  return cached;
}

export function buildPack(): ArtPack {
  const { palette, lightness: L } = paletteData();
  return {
    version: PACK_VERSION,
    palette,
    lightness: L,
    tiles: buildTiles(palette),
    terrain: buildTerrain(palette),
    props: buildProps(palette, L),
    pool: lampPool(palette),
    spill: windowSpill(palette),
    lighting: buildLighting(palette),
    interiors: {
      composer: INTERIOR_COMPOSER_VERSION,
      parts: Object.fromEntries(INTERIOR_PARTS.map((p) => [p.id, p.kind])),
      surfaces: Object.fromEntries(INTERIOR_SURFACES.map((s) => [s.id, s.on])),
    },
    works: { rules: WORKS_RULES_VERSION, kinds: WORKS_KINDS, phases: WORKS_PHASES, parts: buildWorksParts(palette, L) },
  };
}

export { composeCharacter, faceLeft, lookFromSeed, PLAYER_LOOK, FRAMES, FACINGS, ANCHOR, type Look } from "./characters";
export { buildFacade, type FacadeSpec, type Facade } from "./buildings";
export { groundTile, TERRAINS } from "./tiles";
export { TerrainPainter, tileOf, TERRAIN, V1_NAMES, V2_CODES, V2_NAMES, CONNECTOR_KINDS, type TerrainView, type ConnectorView } from "./terrain";
export { END_KINDS, END_FACINGS, endPropVariant, type StreetEndView } from "./ends";
export type { Pool } from "./props";
export { composeInterior, renderInterior, flattenInterior, interiorSeed, placeholderPeople, placeholderLook, sitCut, interiorGrade, gradeImage, gradeRoom, BLOB, BAND, validateRecipe, reachable, TILE, type InteriorRoom, type InteriorSprite, type InteriorGrade, type Actor } from "./interiors";
export { parseInteriorRecipes, recipeFor, HERE_AS, type InteriorRecipe, type SpotDef, type HotspotDef, type HereAs, type Facing } from "./interiorsRecipes";
export { worksLook, workerLook, wearLevel, WORKS_KINDS, WORKS_PHASES, WORKS_RULES, WORKS_RULES_VERSION, type WorksKind, type WorksPhase, type WorksLook, type WorksPart } from "./works";
export { composeWorks, worksKit, type WorksSite, type ComposedWorks } from "./worksCompose";
export { composePitch, PITCH_INSET, PITCH_RULES_VERSION, type PitchRect, type ComposedPitch } from "./pitch";
