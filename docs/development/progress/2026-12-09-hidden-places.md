# Hidden places (G2)

**Date:** 2026-12-09
**Status:** done. Four hidden place kinds are content; worldgen adds them to towns after every other place; the knowledge ledger's `place` subject says whether the player has found one; every view that lists places leaves out the ones not found. No save change (no new state: the ledger already holds `Subject::Place`). Outcomes move on purpose (new places, new overheard and talk lines), so the pins were re-recorded.

Design: DEC-090 D7, TOWN_GENERATION §11, DEC-091 (the ledger), DEC-079 (nothing critical only at a hidden place), DEC-051 (list-view parity).

## Which places start hidden (content)

A place kind with a `hidden` block (`content/base/places.jsonc`; `HiddenPlaceDef` in `mandate-content/src/types/places.rs`):

```jsonc
"hidden": { "hoods": ["core", "inner"],      // neighbourhood kinds it may stand in (the first the town has)
            "chance": 0.6,                    // keyed draw per town (default 1)
            "walk": ["evening", "late_night"],// day parts walking finds it (any if empty)
            "no_walk": false,                 // never found by walking by chance
            "looks_like": "shop" }            // shop | warehouse | shed | terrace, drawn until found
```

| Kind | Where | Offers | Found by |
|---|---|---|---|
| `back_room` | core or inner, always | lobby, trade favour (also late), overheard | walking evenings and late; the diner's intro (heard); an overheard tip (heard); the diner owner's "who runs things" lead (go there) |
| `works_yard` | industrial, always | lobby, trade favour | walking mornings and afternoons; the union hall's intro (known); "listen at the gate"; the lookout's view |
| `allotments` | suburb or inner, 60 % | be seen, overheard | walking mornings and afternoons; the community centre's intro (heard); the lookout's view |
| `lookout` | rural, suburb or inner, 50 % | take in the view (new verb) | walking at any time; the park's intro (heard) |

Worldgen (`mandate-worldgen/src/places.rs`, `hidden`) runs after the works are founded, appends the places (so no existing id moves) with a keyed draw (`Stream::Worldgen`, `[HIDD, town, kind]`), unnamed and open.

Validation (`validate_hidden`): real neighbourhood kinds; `chance` in 0..1; `looks_like` one of four; a `layout`; no fallback to or from a hidden kind; not a pseudo-location; and every action is offered by an ordinary place too, because auto-routing tries places before home and the streets and must never lead to a hidden place not found. A `hidden_places` grant is for a visit's introduction or a verb only, never the primer, a start or a local option. Tests: `mandate-content/tests/hidden_places.rs`.

## How the player learns of them (the ledger's producers)

- **Walking** (`player::knowledge::walk_streets`, from the arrival hook `places::arrive`): arriving on a neighbourhood's streets (`MoveTo`/`Go`, the same in the list view) finds its hidden places whose `walk` day parts hold, or any the player has heard of. Source: `Action { action: "walk" }`.
- **Being shown**: a visit's introduction or a verb's `learn` with `{ "subject": "hidden_places", "which": "here" | <kind> }` (`resolve`).
- **Tips**: overheard lines with a `place` teach (`overheard.tip.back_room`) and talk lines with a lead to a place kind (`line.runs.fb.diner.back`).
- **Arriving there**: `arrive_at` teaches a hidden place `known` on any arrival (a lead followed, a command naming it). Visiting is never refused.
- **Storylines**: the existing narrative `reveal_place` effect reaches hidden kinds (no base content uses it yet).

A place `heard` of has a standing notebook lead, `lead-notebook-hidden-place`, to the streets of its neighbourhood (never to the place itself).

## How they are redacted (views)

`mandate-protocol/src/knowledge.rs`: `place_is_hidden` reads the content; `place_listed` is true unless hidden and below `known`. The town (`TownPlacesView` spots, which the Places tab, the street's signs and the pocket read), the map (`MunicipalityView.places`), the town map layers and talk's "about a place" list use it; the notebook's search reads only its entries and gaps, and places are never gaps; the lab switch and player-less runs list everything (`knows`). The layout needs the lots before they are found, so `TownPlacesView.hidden` and `MunicipalityView.hidden` carry `HiddenLotView { place, neighborhood, kind_key, looks_like }` for the hidden places not listed. The web plans them with the others (the plan is the same before and after, so finding one moves nothing) and the dress draws each as its `looks_like` building, unnamed, with no place behind its door (`layoutV2/dress.ts`, `townInput.ts`, `gameTown.ts`, `useTownLayout.ts`).

## Tests

`mandate-wasm/tests/hidden_places.rs`: towns have hidden places after every other; redaction until known (and the lab lists all); walking by day part or after a tip; being shown (union hall, lookout verb); an overheard tip; a talk lead followed; the K6 guard (an omniscient and a default ledger give the same world apart from the ledger). Web: `townInput.test.ts` (same plan before and after, plain building until found). E2E: `web/e2e/hidden-places.spec.ts` (phone at 390 px and desktop; its seed is the new requirement `union_hall_shows_the_works_yard` in `mandate-seeds`). Screenshots (`HIDDEN_SHOTS=<dir>`): `img/hidden-places-*.png`.

Re-recorded: the spine proof pins (`mandate-cli/src/lab/proof.rs`), `tests/seeds.json` (the new requirement; no other seed moved), the base layout recipe (`web/src/hub/layoutV2/registry/base.json`, the four kinds' layouts) and the web fixtures written by `mandate-wasm` tests (`MANDATE_WRITE_FIXTURES=1`). Two older tests in `mandate-wasm/tests/knowledge.rs` assumed every place is listed with an empty ledger; they now check the ordinary places are and the hidden ones come as lots.

Engine size (`scripts/build-wasm.sh`): 8,210,021 bytes raw (2,545,589 gzipped) on the base, 8,222,858 (2,550,383) after: 12,837 raw and 4,794 gzipped more.

## Seams left for E9–E11

- E9 secrets: a hidden place is a `Subject::Place`; a secret can be told at one (a visit intro grant) or point to one (`reveal_place`).
- E10–E11 walking rewards: `findable_on_streets` is the walking hook; curiosities can join it on the same arrival.
- Not built: a glimpse in the plan (the path, the gate), the notebook's Places tab, the arc stage `learn` of a place actor.
