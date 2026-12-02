# Four more interiors: the works, the clinic, the school, the business association (round 10)

**Date:** 2026-12-02
**Status:** done. No engine outcome changes (presentation, content data the simulation never reads, and one view value); no save change.

Design: DEC-088 (interiors are recipes, presentation only), M6_CHECKLIST "More indoor places" (owner, 2026-12-01: "We should also add more indoor places"). Model: round 9 (`progress/2026-11-30-four-interiors-entering-on-arrival-walking.md`).

## The rooms

`content/base/interiors.jsonc` gains four recipes (version 1 each); `places.jsonc` names them:

- **The works** (13×11, `interior.works`): one room for the factory, the mill, the mine and the port (the recipe's `place` is the factory, `also` the other three). The manager's office on its platform in the corner behind a rail, the head's desk (the plant manager, or at a port the harbourmaster, presides); the shop floor with two lines of lathes, or lathes and a fitters' bench (`shop_floor`: the tour, and the plant arc's tour beat); the clocking-in board with the card rack, where short time and a closure notice are posted (`clocking_board`: the place's agenda: the stories' decisions and scenes here, and any visit no other hotspot names); the time clock inside the door (`works_gate`: listening at the gate, the photo with its risk, the plant arc's gate beat); the steward's corner with the tea urn and two stools (the first worker spot: the shop steward sits there).
- **The clinic** (12×9): the waiting list on a whiteboard over the bench (`waiting_list`: the newcomers' "an hour in the waiting room" beat, and the agenda); the consulting room's door with the doctor beside it (`consulting_room`: half an hour with the doctor); reception (`reception`: how stretched the service is); rows of chairs, or a bench and a low table.
- **The school** (13×11): the hall the stories call meetings in (four arcs cast the school as the hall): a stage with the top table (the head teacher presides there) and the lectern (`school_lectern`: the agenda, an arc's hall meeting among it), three rows of small chairs or two and the mats, the wall bars, the children's paintings, the noticeboard (`school_notices`: how stretched the school is) and the head's office door (`heads_office`: half an hour with the head).
- **The business association** (12×9): the chair's desk under the founder (`chairs_desk`: fundraising with the chair; `occupation.business_leader` presides), the members' table, long or short with armchairs by the window (`members_table`: lobbying is had by talking; the agenda: where the developer, the buyer's firm and the budget's business voices meet), bookcases of bound reports, the members' notices over the sideboard with the tea.

Pixelkit: ten parts (`machine`, `workbench`, `crates`, `time_clock`, `clock_cards`, `school_chair`, `drawings`, `wall_bars`, `whiteboard`, `bookcase`), no palette colour, the existing rooms and their goldens unchanged (`PACK_VERSION` stays `mandate-p0.9`); the part cap in the test went from 75 to 85 for them (82 parts). The catalogue `interior_parts.json` regenerated. Goldens pinned for the four rooms.

## Interfaces

- `InteriorRecipe.also` (content type, schema regenerated): other place kinds a recipe furnishes. Validation: each a place kind, none named twice; a hotspot's actions, services and verbs must be every furnished kind's; a kind's `interior` may name a recipe whose `place` or `also` has it.
- `HotspotDef.verbs`: visit verbs done at the hotspot: the kind's verb ids, or an arc visit beat by its button key (`verb_key`, which the place view sends as `VerbOfferView.name_key`). Validated against the kinds' `verbs` and every arc's visit beats. A hotspot with only verbs offers something.
- `OccupationDef.presides` (presentation; the simulation never reads it): heads the place they work at without leading an organisation. Set for the head teacher, the GP, the dean and the harbourmaster. `PlacePanelView.here_as` says `presiding` for a leader or one who presides at their own place.
- Web: `hotspotOffers` lists a hotspot's own verbs, and at an agenda hotspot the view's verbs no hotspot of the room names (`HotspotContext.placed`, `placedVerbs`; the room passes them).
- Seeds: `town_with_the_round_ten_rooms` (seed 1).

## Tests

- `crates/mandate-content/tests/interiors.rs`: eleven recipes, the works named by four kinds; a hotspot verb that is neither the kinds' nor an arc beat's is refused, as is one only some furnished kinds have; `also` checks.
- `crates/mandate-wasm/tests/interior_views.rs`: round 10's four views carry their recipe and each has its head presiding; writes `web/src/interior/fixtures/places-round10.json` (round 9's fixture unchanged).
- pixelkit: round 10's hotspots, verbs and heads; a verbs-only hotspot is valid; palette and budgets; goldens.
- vitest `src/interior/round10.test.ts` (recipes, heads at the head's spot, verbs at their hotspots and the agenda's rest, every hotspot tapped on its tile with the room full, 40 seeds), `scale.test.ts` (the four rooms fill a phone).
- Playwright `e2e/interiors-round10.spec.ts` (desktop, phone): the works by a tap (the tour on the shop floor; the gate's verbs and the photo's risk), the clinic by the town map (the service at reception), the school by the Places tab (half an hour with the head), the business association by a tap (fundraising with the chair); on a 390×844 phone at 2× each room fills the width and every hotspot shown opens by a tap on its tile. Specs that expected a panel at these places: `places-purpose.spec.ts` turns quick mode on; the "places without a room" lists in `interiors.spec.ts`, `walkable-town.spec.ts` and `keyboard-walk.spec.ts` lose the four.

## Not done

- A talk beat at a hotspot: the plant arc's talks with the manager and the steward, the water's with the doctor, are had by tapping the person (the manager at the desk, the steward in the corner, the doctor by the door). A hotspot cannot list "talk to the steward about short time": the view carries no talk beats by place. A place on a talk beat's need (as the scene need has) would let the steward's corner list it.
- The developer's, the buyer's and the budget's own beats are talks or scenes elsewhere (the plot, the old works, the proposer's workplace); none is a visit at the business association, so its agenda shows them only as decisions or scenes held there.
