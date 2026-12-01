/// <reference types="node" />
// The front pages' pictures across worlds (progress/2026-12-01-front-followups.md):
// drafts seeds through the engine's Node WASM build, plans each opening's town
// from the engine's views exactly as the draft screen does (the `municipality`
// view's places, the town's geography and state, layout v2, the dress pass),
// and lists the openings whose picture is not found in the layout (`focusCell`
// falls back to the town hall). Runs only when asked:
//   cd web && PICTURE_PROBE=1 npx vitest run src/screens/draft/pictureProbe.test.ts
// PICTURE_PROBE_SEEDS (comma-separated, default 1–20), PICTURE_PROBE_SIZES
// (default small,medium), PICTURE_PROBE_RECENT=1 (each draft is told the last
// one's openings, as a returning device is), PICTURE_PROBE_OUT (a file for the
// full list). Needs target/wasm-node (scripts/build-wasm.sh);
// MANDATE_WASM_NODE overrides its directory.
import { createRequire } from "node:module";
import { writeFileSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import type { DraftView } from "../../engine/protocol/DraftView";
import type { LayoutContentView } from "../../engine/protocol/LayoutContentView";
import type { MunicipalityView } from "../../engine/protocol/MunicipalityView";
import type { RequestBody } from "../../engine/protocol/RequestBody";
import type { TownGeographyView } from "../../engine/protocol/TownGeographyView";
import type { TownStateView } from "../../engine/protocol/TownStateView";
import type { WorldSizeDto } from "../../engine/protocol/WorldSizeDto";
import { dressStateOf } from "../../hub/gameTown";
import { dressTown } from "../../hub/layoutV2/dress";
import { planTown } from "../../hub/layoutV2/plan";
import { recipeFromView } from "../../hub/layoutV2/registry";
import { geoFromEngine } from "../../hub/townGeoAdapter";
import { townInputFromMunicipality } from "../../hub/townInput";
import { townSeed } from "../../hub/townLayout";
import { focusCell } from "./townPrintDraw";

const env = process.env;

describe.skipIf(env.PICTURE_PROBE !== "1")("the front pages' pictures across worlds (probe)", () => {
  it("finds every opening's picture in its town's layout", { timeout: 3_600_000 }, () => {
    const here = path.dirname(fileURLToPath(import.meta.url));
    const dir = env.MANDATE_WASM_NODE ?? path.resolve(here, "../../../../target/wasm-node");
    const require = createRequire(import.meta.url);
    const { WasmSession } = require(path.join(dir, "mandate_wasm.js")) as { WasmSession: new () => { handle(s: string): string } };
    const seeds = (env.PICTURE_PROBE_SEEDS ?? Array.from({ length: 20 }, (_, i) => i + 1).join(",")).split(",");
    const sizes = (env.PICTURE_PROBE_SIZES ?? "small,medium").split(",") as WorldSizeDto[];
    const lines: string[] = [];
    const misses: string[] = [];
    let recent: DraftView["openings"][number]["tag"][] = [];
    for (const size of sizes)
      for (const seed of seeds) {
        const s = new WasmSession();
        let id = 0;
        const send = (body: RequestBody) => {
          const res = JSON.parse(s.handle(JSON.stringify({ protocol_version: 1, request_id: ++id, body })));
          if (res.result.status !== "ok") throw new Error(JSON.stringify(res.result.error));
          return res.result.body;
        };
        send({ kind: "new_game", payload: { seed, size, scenario: null, storyteller: null, local_knowledge: false, recent_openings: env.PICTURE_PROBE_RECENT === "1" ? recent : [] } });
        let draft: DraftView | null = null;
        while (draft === null) {
          const b = send({ kind: "query", payload: { type: "draft_step" } });
          if (b.kind === "draft") draft = b.payload as DraftView;
        }
        recent = draft.openings.map((o) => o.tag);
        const view = send({ kind: "query", payload: { type: "layout_content" } }).payload as LayoutContentView;
        for (const o of draft.openings) {
          const muni = send({ kind: "query", payload: { type: "municipality", id: o.town } }).payload as MunicipalityView;
          const geo = send({ kind: "query", payload: { type: "town_geography", id: o.town } }).payload as TownGeographyView;
          const st = send({ kind: "query", payload: { type: "town_state", id: o.town } }).payload as TownStateView;
          let found: string;
          try {
            const map = dressTown(planTown(geoFromEngine(geo, townInputFromMunicipality(muni)), townSeed(seed, muni.name), recipeFromView(view)), dressStateOf(st, null));
            found = focusCell(map, o.picture ?? null).pictured ? "found" : "MISSING";
          } catch (e) {
            found = `NO LAYOUT (${String(e)})`;
          }
          const place = o.picture?.kind === "place" ? muni.places.find((p) => p.id === o.picture?.id) : undefined;
          const what = o.picture === null ? "no picture" : o.picture.kind === "place" ? `place ${o.picture.id} (${place ? place.kind : "not in the town"})` : `hood ${o.picture.id}`;
          const line = `${size} ${seed} town ${o.town} ${o.template}: ${what}, ${found}; ${o.cast.length} people, ${draft.months_ahead} months ahead`;
          lines.push(line);
          if (found !== "found" && o.picture !== null) misses.push(line);
        }
      }
    if (env.PICTURE_PROBE_OUT) writeFileSync(env.PICTURE_PROBE_OUT, `${lines.join("\n")}\n${lines.length} openings, ${misses.length} not found\n`);
    expect(misses).toEqual([]);
  });
});
