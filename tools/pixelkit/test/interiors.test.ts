// Interiors (art round 7, DEC-088): recipe validation, determinism (the same
// recipe version and seed give the same pixels), every spot and hotspot on
// walkable floor reachable from the door, a limited palette, and pinned room
// hashes (goldens for the rooms).
import assert from "node:assert/strict";
import { describe, it } from "node:test";
import { hash32 } from "../src/core/hash";
import type { Indexed } from "../src/core/image";
import { colourCount, offPalette } from "../src/core/lint";
import { composeInterior, flattenInterior, gradeImage, gradeRoom, interiorGrade, optionCombos, placeholderPeople, reachable, renderInterior, TILE, validateRecipe } from "../art/mandate/interiors";
import { PARTS, partSlots, SURFACES, surfaceSlots } from "../art/mandate/interiorsParts";
import { readFileSync } from "node:fs";
import { catalogText, CATALOG_FILE } from "../art/mandate/interiorsCatalog";
import { COUNCIL_CHAMBER, DINER, RECIPES, TOWN_HALL } from "../art/mandate/interiorsContent";
import { furnishes, recipeFor, type InteriorRecipe } from "../art/mandate/interiorsRecipes";
import { buildPack, PACK_VERSION } from "../art/mandate/pack";
import { INTERIOR_SEEDS, INTERIOR_TIMES } from "../art/mandate/samples";

const pack = buildPack();
const pal = pack.palette;
const compose = (r: InteriorRecipe, seed: number) => composeInterior(r, seed, pal, pack.lightness);
const h = (img: Indexed) => hash32(img.w, img.h, ...Array.from({ length: img.h }, (_, y) => hash32(...img.px.subarray(y * img.w, (y + 1) * img.w)))).toString(16);

describe("interior recipes", () => {
  it("are valid for every option combination", () => {
    for (const r of RECIPES) assert.deepEqual(validateRecipe(r), [], r.id);
  });
  it("cover the eighteen rooms (the three of M6, round 9's four, round 10's four, round 11's seven), each once per version, and are plain data (JSON round-trip)", () => {
    assert.deepEqual(RECIPES.map((r) => r.place).sort(), ["back_room", "business_association", "clinic", "community_centre", "council_chamber", "diner", "executive_residence", "factory", "hotel", "market", "news_office", "party_office", "regional_assembly", "school", "tech_campus", "town_hall", "union_hall", "university"]);
    // One room for the works: the factory's, also the mill's, the mine's, the quarry's, the oil field's and the port's.
    assert.deepEqual(furnishes(recipeFor(RECIPES, "factory") as InteriorRecipe), ["factory", "mill", "mine", "quarry", "oil_field", "port"]);
    // One public gallery for the seats of the tiers above.
    assert.deepEqual(furnishes(recipeFor(RECIPES, "parliament") as InteriorRecipe), ["regional_assembly", "parliament"]);
    for (const r of RECIPES) assert.deepEqual(JSON.parse(JSON.stringify(r)), r, r.id);
  });
  it("come from the game's content (content/base/interiors.jsonc), the highest version per place", () => {
    assert.equal(recipeFor(RECIPES, "town_hall")?.version, 2);
    assert.equal(recipeFor(RECIPES, "interior.diner")?.place, "diner");
    assert.equal(recipeFor(RECIPES, "park"), undefined);
    for (const k of ["factory", "mill", "mine", "quarry", "oil_field", "port"]) assert.equal(recipeFor(RECIPES, k)?.id, "interior.works", k);
  });
  it("keep the content check's part catalogue equal to the pack (regenerate: interiorsCatalog.ts --write)", () => {
    assert.equal(readFileSync(CATALOG_FILE, "utf8"), catalogText());
  });
  it("give each place's actions a hotspot (chamber: vote, introduce, amend, withdraw; town hall: draft, file, withdraw; diner: lobby, trade_favor, take_bribe late)", () => {
    const offered = (r: InteriorRecipe) => {
      const all = new Set<string>();
      for (const combo of optionCombos(r)) {
        const opts = r.choices.flatMap((c) => c.options.filter((o) => o.id === combo[c.id]));
        for (const hs of [...r.hotspots, ...opts.flatMap((o) => o.hotspots ?? [])]) for (const a of hs.actions ?? []) all.add(a);
      }
      return all;
    };
    for (const a of ["vote", "introduce", "amend", "withdraw"]) assert.ok(offered(COUNCIL_CHAMBER).has(a), a);
    for (const a of ["draft", "file", "withdraw"]) assert.ok(offered(TOWN_HALL).has(a), a);
    for (const a of ["lobby", "trade_favor", "take_bribe"]) assert.ok(offered(DINER).has(a), a);
    assert.ok(DINER.hotspots.some((x) => x.actions?.includes("take_bribe") && x.late));
  });
  it("give round 9's places their verbs: the press and the leak at the editor's desk, fundraising at the chair's, the public meeting at the lectern, the steward's table; each with the place's agenda", () => {
    const at = (place: string, id: string) => recipeFor(RECIPES, place)?.hotspots.find((x) => x.id === id);
    assert.deepEqual(at("news_office", "editor_desk")?.actions, ["press", "leak_file"]);
    assert.deepEqual(at("news_office", "front_desk")?.services, ["newspaper"]);
    assert.deepEqual(at("party_office", "chairs_desk")?.actions, ["fundraise"]);
    assert.deepEqual(at("party_office", "accounts")?.actions, ["dip_funds"]);
    assert.deepEqual(at("party_office", "canvass_map")?.services, ["internal_polls"]);
    assert.deepEqual(at("community_centre", "lectern")?.actions, ["town_hall"]);
    // The old union archive is dug into there too (round 11).
    assert.deepEqual(at("union_hall", "stewards_table")?.actions, ["lobby", "trade_favor", "investigate"]);
    assert.deepEqual(at("union_hall", "tea_urn")?.services, ["overheard"]);
    for (const [place, id] of [["news_office", "editor_desk"], ["party_office", "chairs_desk"], ["community_centre", "lectern"], ["union_hall", "stewards_table"]] as const) assert.equal(at(place, id)?.agenda, true, `${place} ${id}`);
    // Whoever heads the place (the place view's `presiding`) has the head's spot.
    for (const place of ["news_office", "party_office", "union_hall"]) {
      const r = recipeFor(RECIPES, place) as InteriorRecipe;
      assert.equal(r.cast.presiding?.[0], "head", place);
      assert.ok(r.spots.some((x) => x.role === "head"), place);
    }
  });
  it("give round 10's places their verbs where they happen: the tour on the shop floor, the gate at the gate, the head at the consulting room and the head's office; the agenda at the clocking-in board, the waiting list, the hall's lectern and the members' table", () => {
    const at = (place: string, id: string) => {
      const r = recipeFor(RECIPES, place) as InteriorRecipe;
      return [...r.hotspots, ...r.choices.flatMap((c) => c.options.flatMap((o) => o.hotspots ?? []))].find((x) => x.id === id);
    };
    assert.deepEqual(at("factory", "shop_floor")?.verbs, ["verb.tour_works", "visit-arc-plant-tour"]);
    assert.deepEqual(at("mine", "works_gate")?.verbs, ["verb.listen_at_gate", "verb.photo_op_gate", "visit-arc-plant-gate"]);
    assert.deepEqual(at("clinic", "consulting_room")?.verbs, ["verb.talk_to_head"]);
    assert.deepEqual(at("clinic", "reception")?.verbs, ["verb.visit_service"]);
    assert.deepEqual(at("clinic", "waiting_list")?.verbs, ["visit-arc-newcomers-wait"]);
    assert.deepEqual(at("school", "heads_office")?.verbs, ["verb.talk_to_head"]);
    assert.deepEqual(at("school", "school_notices")?.verbs, ["verb.visit_service"]);
    assert.deepEqual(at("business_association", "chairs_desk")?.actions, ["fundraise"]);
    assert.deepEqual(at("business_association", "members_table")?.actions, ["lobby", "trade_favor"]);
    for (const [place, id] of [["port", "clocking_board"], ["clinic", "waiting_list"], ["school", "school_lectern"], ["business_association", "members_table"]] as const) assert.equal(at(place, id)?.agenda, true, `${place} ${id}`);
    // Whoever heads the place (the place view's `presiding`: the manager, the doctor, the head, the chair) has the head's spot.
    for (const place of ["factory", "clinic", "school", "business_association"]) {
      const r = recipeFor(RECIPES, place) as InteriorRecipe;
      assert.equal(r.cast.presiding?.[0], "head", place);
      assert.ok(r.spots.some((x) => x.role === "head"), place);
    }
  });
  it("catch a hotspot that offers nothing (no actions, services, verbs or agenda)", () => {
    const empty: InteriorRecipe = { ...DINER, hotspots: [...DINER.hotspots, { id: "idle", x: 5, y: 3, w: 1, h: 1, stand: { x: 5, y: 4 }, facing: "up" }] };
    assert.match(validateRecipe(empty).join("\n"), /hotspot idle offers nothing/);
    const agenda: InteriorRecipe = { ...DINER, hotspots: [...DINER.hotspots, { id: "idle", agenda: true, x: 5, y: 3, w: 1, h: 1, stand: { x: 5, y: 4 }, facing: "up" }] };
    assert.doesNotMatch(validateRecipe(agenda).join("\n"), /offers nothing/);
    const verbs: InteriorRecipe = { ...DINER, hotspots: [...DINER.hotspots, { id: "idle", verbs: ["verb.be_seen"], x: 5, y: 3, w: 1, h: 1, stand: { x: 5, y: 4 }, facing: "up" }] };
    assert.doesNotMatch(validateRecipe(verbs).join("\n"), /offers nothing/);
  });
  it("catch broken recipes: unknown parts, overlaps, spots off the floor or out of reach, sitting without a seat", () => {
    const broken: InteriorRecipe = {
      ...DINER,
      pieces: [...DINER.pieces, { part: "no_such_part", x: 6, y: 6 }, { part: "plant_tall", x: 5, y: 3 }, { part: "rail", x: 0, y: 7, len: 12 }],
      spots: [...DINER.spots, { id: "inside_counter", role: "patron", x: 6, y: 3, facing: "down" }, { id: "on_floor", role: "patron", x: 6, y: 6, facing: "down", pose: "sit" }],
      hotspots: [...DINER.hotspots, { id: "far", actions: ["lobby"], x: 0, y: 0, w: 1, h: 1, stand: { x: 6, y: 6 }, facing: "up" }],
    };
    const errs = validateRecipe(broken).join("\n");
    assert.match(errs, /unknown part "no_such_part"/);
    assert.match(errs, /plant_tall overlaps diner_counter/);
    assert.match(errs, /spot inside_counter at \(6, 3\) is not on walkable floor/);
    assert.match(errs, /not reachable from the door/);
    assert.match(errs, /spot on_floor sits but \(6, 6\) has no seat/);
    assert.match(errs, /hotspot far: its stand \(6, 6\) is not next to it/);
  });
});

describe("interior rooms", () => {
  it("are deterministic: the same recipe and seed give the same pixels, sprites, spots and render", () => {
    for (const r of RECIPES) {
      const a = compose(r, 23);
      const b = compose(r, 23);
      assert.deepEqual(a.base.px, b.base.px);
      assert.deepEqual(a.sprites.map((s) => [s.part, s.x, s.y, s.key, h(s.img)]), b.sprites.map((s) => [s.part, s.x, s.y, s.key, h(s.img)]));
      assert.deepEqual(a.spots, b.spots);
      assert.deepEqual(a.walk, b.walk);
      const ra = renderInterior(a, pal, pack.lighting, INTERIOR_TIMES.evening, placeholderPeople(a, pal, pack.lightness, 5));
      const rb = renderInterior(b, pal, pack.lighting, INTERIOR_TIMES.evening, placeholderPeople(b, pal, pack.lightness, 5));
      assert.deepEqual(ra.data, rb.data);
    }
  });
  it("vary with the seed (materials, arrangement or decoration) and every option is reachable by some seed", () => {
    for (const r of RECIPES) {
      const flats = new Set(INTERIOR_SEEDS.map((s) => h(flattenInterior(compose(r, s)))));
      assert.equal(flats.size, INTERIOR_SEEDS.length, r.id);
      const seen = new Set<string>();
      for (let s = 1; s <= 60; s++) for (const [k, v] of Object.entries(compose(r, s).picks)) seen.add(`${k}=${v}`);
      for (const c of r.choices) for (const o of c.options) assert.ok(seen.has(`choice:${c.id}=${o.id}`), `${r.id}: ${c.id}=${o.id} never picked`);
    }
  });
  it("put every spot and hotspot stand on walkable floor reachable from the door (60 seeds each, with the parts the seed chose)", () => {
    for (const r of RECIPES) {
      for (let s = 1; s <= 60; s++) {
        const rm = compose(r, s);
        const reach = reachable(rm.cols, rm.rows, rm.walk, rm.door);
        const ok = (x: number, y: number, what: string) => {
          const k = y * rm.cols + x;
          assert.notEqual(rm.walk[k], TILE.blocked, `${r.id} seed ${s}: ${what} on a blocked tile`);
          assert.equal(reach[k], 1, `${r.id} seed ${s}: ${what} unreachable`);
        };
        assert.equal(rm.walk[rm.door.y * rm.cols + rm.door.x], TILE.floor);
        for (const sp of rm.spots) {
          ok(sp.x, sp.y, `spot ${sp.id}`);
          if (sp.pose === "sit") assert.equal(rm.walk[sp.y * rm.cols + sp.x], TILE.seat, `${r.id} seed ${s}: ${sp.id} sits on no seat`);
        }
        for (const hs of rm.hotspots) ok(hs.stand.x, hs.stand.y, `hotspot ${hs.id}`);
      }
    }
  });
  it("seat sitters between a seat and its front: every seated spot has a seat sprite with a hip height", () => {
    for (const r of RECIPES) {
      const rm = compose(r, 47);
      for (const sp of rm.spots.filter((x) => x.pose === "sit")) {
        const seat = rm.sprites.find((x) => x.sitY && sp.x >= x.tiles.x && sp.x < x.tiles.x + x.tiles.w && sp.y >= x.tiles.y && sp.y < x.tiles.y + x.tiles.h);
        assert.ok(seat, `${r.id}: ${sp.id}`);
      }
    }
  });
  it("grade layer by layer as the reference renderer does (the game's canvas path: base, then sprites and people by depth)", () => {
    for (const r of RECIPES) {
      const rm = compose(r, 23);
      for (const minutes of [INTERIOR_TIMES.day, INTERIOR_TIMES.evening]) {
        // Seated people only (no blob shadows, which the game draws on the canvas).
        const actors = placeholderPeople(rm, pal, pack.lightness, 5).filter((a) => !a.feet);
        const ref = renderInterior(rm, pal, pack.lighting, minutes, actors);
        const g = interiorGrade(rm, pal, pack.lighting, minutes);
        const graded = gradeRoom(rm, g);
        const out = new Uint8Array(graded.base.data);
        const layers: { data: Uint8ClampedArray; x: number; y: number; w: number; h: number; key: number }[] = [];
        rm.sprites.forEach((s, i) => {
          const gs = graded.sprites[i] as { img: Uint8ClampedArray; front: Uint8ClampedArray | null };
          layers.push({ data: gs.img, x: s.x, y: s.y, w: s.img.w, h: s.img.h, key: s.key });
          if (s.front && gs.front) layers.push({ data: gs.front, x: s.x, y: s.front.y, w: s.front.img.w, h: s.front.img.h, key: s.front.key });
        });
        for (const a of actors) layers.push({ data: gradeImage(g, a.img, a.x, a.y), x: a.x, y: a.y, w: a.img.w, h: a.img.h, key: a.key });
        layers.sort((a, b) => a.key - b.key);
        for (const l of layers) {
          for (let y = 0; y < l.h; y++) {
            for (let x = 0; x < l.w; x++) {
              const j = (y * l.w + x) * 4;
              const X = l.x + x;
              const Y = l.y + y;
              if (!l.data[j + 3] || X < 0 || Y < 0 || X >= rm.w || Y >= rm.h) continue;
              out.set(l.data.subarray(j, j + 4), (Y * rm.w + X) * 4);
            }
          }
        }
        assert.deepEqual(out, ref.data, `${r.id} at ${minutes}`);
      }
    }
  });
  it("fit a phone: at most 14 tiles wide and 13 deep", () => {
    for (const r of RECIPES) assert.ok(r.cols <= 14 && r.rows <= 13, r.id);
  });
});

describe("interior palette", () => {
  it("uses only master palette colours, adds none, and stays within budgets (room ≤ 56, furniture ≤ 14, surfaces ≤ 6)", () => {
    assert.equal(pal.colors.length - 1, 114, "the interiors add no palette colours");
    const n = pal.colors.length - 1;
    for (const r of RECIPES) {
      for (let s = 1; s <= 40; s++) {
        const rm = compose(r, s);
        const flat = flattenInterior(rm, placeholderPeople(rm, pal, pack.lightness, s));
        assert.equal(offPalette(flat, n), 0);
        assert.ok(colourCount(flattenInterior(rm)) <= 56, `${r.id} seed ${s}: ${colourCount(flattenInterior(rm))} colours`);
        for (const sp of rm.sprites) assert.ok(colourCount(sp.img) <= 14, `${r.id} seed ${s}: ${sp.part} has ${colourCount(sp.img)} colours`);
      }
    }
    for (const sf of SURFACES) assert.ok(colourCount(surfaceSlots(sf.id)) <= 6, sf.id);
  });
  // The cap: round 9's seven parts took it from 70 to 75 (72 parts); round 10's ten (the lathe, the workbench,
  // crates, the time clock and its card rack, small chairs, children's paintings, wall bars, the whiteboard, a
  // bookcase) for its four rooms take it to 85 (82 parts). Round 11's twenty-four (the market's stalls, their
  // goods, awnings, bunting, sacks and flowers; the hotel's lift, keys, sofa, chandelier, laid table and piano; the
  // globe; the campus's servers, beanbags and table tennis; the back room's cards, barrel and dartboard; a fireplace)
  // for its seven rooms take it to 106.
  it("draws every part (30–60 interior parts, as round 7 asks, plus round 9's seven, round 10's ten and round 11's twenty-four for fifteen rooms: 106 at most) and every part parses at its strip lengths", () => {
    assert.ok(PARTS.length + SURFACES.length >= 30 && PARTS.length <= 106, `${PARTS.length} parts`);
    for (const p of PARTS) for (const len of p.strip ? [1, 2, 5] : [1]) assert.ok(partSlots(p.id, len).px.some((v) => v !== 0), p.id);
  });
});

describe("interior goldens", () => {
  // Pinned rooms (flattened, no people): a change fails here. Update deliberately, with the pack version.
  const PINNED: Record<string, string> = {
    "interior.council_chamber@1 11": "84f30169",
    "interior.council_chamber@1 23": "1b12250a",
    "interior.council_chamber@1 47": "ce2e67db",
    "interior.council_chamber@1 90": "7c89ae8c",
    "interior.town_hall@2 11": "ede46dc0",
    "interior.town_hall@2 23": "996ce828",
    "interior.town_hall@2 47": "271fa229",
    "interior.town_hall@2 90": "5fe68e96",
    "interior.diner@1 11": "86a9a7a0",
    "interior.diner@1 23": "95c8d03",
    "interior.diner@1 47": "1e5c25e0",
    "interior.diner@1 90": "b4a4414f",
    "interior.news_office@1 11": "ca4de8d5",
    "interior.news_office@1 23": "b02b10d3",
    "interior.news_office@1 47": "b30d71f8",
    "interior.news_office@1 90": "f8b9f45b",
    "interior.party_office@1 11": "18d578ce",
    "interior.party_office@1 23": "b99307bc",
    "interior.party_office@1 47": "56c2c54e",
    "interior.party_office@1 90": "639c2717",
    "interior.community_centre@1 11": "8fbd4160",
    "interior.community_centre@1 23": "50a8b72",
    "interior.community_centre@1 47": "83059c0f",
    "interior.community_centre@1 90": "1430ed9e",
    "interior.union_hall@1 11": "1ae48cce",
    "interior.union_hall@1 23": "b8d8a9a1",
    "interior.union_hall@1 47": "5577031c",
    "interior.union_hall@1 90": "5c4bbd3",
    "interior.works@1 11": "4542a0c",
    "interior.works@1 23": "a1f8f45a",
    "interior.works@1 47": "f2246fcd",
    "interior.works@1 90": "3a646bc1",
    "interior.clinic@1 11": "8368503b",
    "interior.clinic@1 23": "141ab35d",
    "interior.clinic@1 47": "95f7cbed",
    "interior.clinic@1 90": "ef9c88a5",
    "interior.school@1 11": "415b0dd9",
    "interior.school@1 23": "2940f1d1",
    "interior.school@1 47": "f6c8ffb3",
    "interior.school@1 90": "7bea1e40",
    "interior.business_association@1 11": "65907480",
    "interior.business_association@1 23": "492005ee",
    "interior.business_association@1 47": "a564b88c",
    "interior.business_association@1 90": "43594229",
    "interior.market@1 11": "5159794f",
    "interior.market@1 23": "31506d6f",
    "interior.market@1 47": "56778e5f",
    "interior.market@1 90": "1605b1f1",
    "interior.hotel@1 11": "123b45b9",
    "interior.hotel@1 23": "1e0e81e8",
    "interior.hotel@1 47": "99246681",
    "interior.hotel@1 90": "18165d3b",
    "interior.university@1 11": "c5acce89",
    "interior.university@1 23": "c5b35ea5",
    "interior.university@1 47": "91f436a1",
    "interior.university@1 90": "aedc6f4a",
    "interior.tech_campus@1 11": "2a7dfcf5",
    "interior.tech_campus@1 23": "d496bc51",
    "interior.tech_campus@1 47": "96b296a5",
    "interior.tech_campus@1 90": "11660863",
    "interior.assembly@1 11": "fe6d7848",
    "interior.assembly@1 23": "14e1fc81",
    "interior.assembly@1 47": "6f48be46",
    "interior.assembly@1 90": "fc1be01",
    "interior.executive_residence@1 11": "5e0b6b3c",
    "interior.executive_residence@1 23": "7a7a4762",
    "interior.executive_residence@1 47": "1ec5c530",
    "interior.executive_residence@1 90": "72f5ddd1",
    "interior.back_room@1 11": "7f839a2a",
    "interior.back_room@1 23": "3d7f0705",
    "interior.back_room@1 47": "436cce28",
    "interior.back_room@1 90": "23a32ca3",
  };
  it("match the pinned rooms", () => {
    assert.equal(PACK_VERSION, "mandate-p0.13");
    const now: Record<string, string> = {};
    for (const r of RECIPES) for (const s of INTERIOR_SEEDS) now[`${r.id}@${r.version} ${s}`] = h(flattenInterior(compose(r, s)));
    if (process.env.UPDATE_GOLDENS) {
      console.log(JSON.stringify(now, null, 1));
      return;
    }
    assert.deepEqual(now, PINNED);
  });
});
