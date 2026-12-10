# Fallible answers and power shapes: FA1+PS1 to FA3+PS3 (engine)

**Date:** 2026-12-10
**Status:** done (engine). Towns differ in how power is held (DEC-117), and people can be wrong about who holds it (DEC-091, amended). The player's ledger keeps claims with their sources and derives a belief with a confidence word. A speaker says what they believe, more often wrong the further they stand from power, with the same answer all month. The broker openings act on the believed person; acting on a wrong belief pays its price, does what FALLIBLE_ANSWERS §5 says and refutes only the claim acted on. The web views and the notebook (FA4) and the lab (FA5) are next. M6 checklist, (b) "Fallible answers and power shapes": FA1–FA3 marked done.

Built on dcd8872. Save format **v61**. WASM 8,513,301 bytes.

## Power shapes (PS1–PS3)

- **The registry** `content/base/power_shapes.jsonc` (Rust types `mandate-content/src/power_shapes.rs`, kind `power_shapes`): patron, open, camps, family, paper, nobody. Each has a weight, `when` (the one condition language), its holders, `vote_scale`, `exposable` and the order of the errors people make (`errors`). Validation: one shape with no conditions, `shape.*` ids, positive weights, `vote_scale` in [0, 2], known occupations.
- **New conditions** (tier local): `power_shape`, `seat_share` (the executive's or the largest party's share of the town's legislature), `organisations` (leaders in town, of any stake or the town's), `kin_in_posts`, `outlet` (a paper of the town with reach), and `believes_nobody` (talk only).
- **The town's shape** is stored on its character (`TownCharacter::shape`: id, holders, the family's surname, generation, since). Drawn by weight among the shapes whose `when` holds, by a keyed draw on the town and generation (`Stream::Npc`, `KEY_SHAPE`); kept while `when` holds and its holders are found, else drawn again. History draws before the towns have their people and press, so worldgen draws every shape afresh as play begins (`characters::draw_shapes`, one line in `mandate-worldgen/src/lib.rs` after `media::generate`); without it only patron, open and family were ever drawn. `shape.nobody` fits where no party holds a majority (largest share at most 0.5; the design's 0.4 never occurs in small worlds). `TownCharacter::broker` is now the shape's leading holder (`None` under nobody), so every existing reader keeps working; under patron it is today's broker.
- **The vote term per shape** (`town::broker_pull`, `BrokerPull::felt`): the lead's pull, scaled by `vote_scale` (paper 0.5, nobody none); under camps the second camp pulls on its own stake, each member by their own compliance to each; under family, kin follow the head fully.
- **Lines by shape** (`line.runs.shape.camps|family|paper|open`, `line.runs.believed_nobody*`), for anyone but the broker, a holder or an officeholder.

## Fallible answers (FA1–FA3)

- **Claims in the ledger** (`player/knowledge.rs`): `Entry::claims` (left out while empty), each a value (`ClaimValue`: a person, nobody, a seat or not standing, a gossip fact), its sources (date, `Source`, the speaker's circle, first-hand) and `refuted`. Independence: not the same person, workplace or party; a background source (start, local option, primer, migrated, lab) counts as two. `Confidence`: one says, people agree, seen. The belief is derived (`KnowledgeLedger::belief`, `knowledge::believed`), never stored; `lab_omniscient` and a missing player read the truth, seen, and an entry at `heard` or above with no claim at all (a level set by a path that records none) reads the truth as before claims.
- **FA1:** a source that is not talk records the truth as a claim; talk records the speaker's belief through a line's `claim` (`speaker_belief`, `visible_power` for the safe answers, `admitted` for the holder at depth, first-hand). A rival filing refutes other claims on their plans and is seen (`settle_rival_plans`).
- **FA2** (`characters/knows.rs`): `closeness` (what public facts say they know, a post or an organisation they lead, working at a holder's place, a tie with a holder; `talk_params.fallible`), `accuracy` = base + closeness × slope within [min, max], and one keyed draw per speaker, subject and month (`Stream::Dialogue`, `KEY_BELIEF`). A wrong answer follows the shape's `errors` (their boss, someone they resent, the visible power, the other camp, the relative they deal with, an occupation, nobody); a holder names themself, coy; nobody names the player. Rival plans: the post they hold or the step up, else not standing. Gossip: what they hide, owe or are close to, else the rumour their role invites.
- **FA3** (`actions/broker.rs`): openings are offered with the believed person (`known_brokers`, `believed_broker`); `Preview::wrong` when that person holds none of the town's power. Lobbying moves no member but the favour is spent; a favour is owed but delivers nothing; opposing offends them, leaves the broker untouched, and the members think less of the player (`wrong_oppose_opinion`); an exposé misfires for certain (also of power held in the open, `exposable: false`, refuting nothing). Each refutes the claim acted on. The lobbying argument "the broker wants this" reads the believed holder. NPCs act on the truth.
- **Views (minimal):** the person sheet's `is_broker`, the town's broker and a member's broker reason read the belief.

## Save (v61)

`TownCharacter::shape`, `Entry::claims`, the new conditions. Migration `power_shapes` carries nothing; on load (`knowledge::on_load`), every entry on who runs things or the rival's plans at known or above that holds no claim gets one claim of the live truth, `Migrated` (FALLIBLE_ANSWERS §6.7), which changes nothing in a save made since (every such entry holds one). The shape is drawn at the next monthly pass.

## Tests

- `crates/mandate-worldgen/tests/fallible.rs`: the same seed draws the same shapes and claims; every shape is drawn in 48 worlds; error falls with closeness and holds all month; a wrong answer names neither the truth nor a holder (but the other camp or a relative); a row each of FALLIBLE_ANSWERS §5 (lobby, favour, oppose, expose, the rival's plans); a failed opening refutes only the claim acted on.
- `player/knowledge.rs` unit test: claims, independence, the belief, refutation, the save.
- Worlds moved (the burn-in's votes follow the shape), so tests that leaned on a world were re-picked with a dated note: `arc_pacing` 2→3, `arcs` 3→5, `arcs_batch1` 6→4, `arcs_batch2` buyer (2,2)→(2,0), `broker_rest` skips a seed whose funding was already told, `exchange` [1, 99]→[1, 3], wasm `draft` AHEAD 626→686, `knowledge` empty ledger 19→29, `playtest_logic` whip tests 31→37, `why_left` old ask 50→52 (seeds 51 and 53 fail on the base too: an ended ask's event loses a cast member's name, a follow-up); `talk_note26` skips every holder (a holder answers coy, as the broker does) and `talk`'s leak check allows the person a speaker named as running things (a claim the player holds); `tests/seeds.json` `works_site_at_home_early` 217→333 (no seed within 64 of 217).
- Re-recorded (`scripts/repin.sh`): seeds, the state-shape fingerprint (v61), the town geography (fe9d87bb→a572d890, both pins), the v18 fixture, the asks fixture, the spine proof's PINS and BEFORE_ARCS.

## Checks

`cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`, the per-crate tests (content, core, sim, worldgen, save, protocol, wasm with `MANDATE_WRITE_FIXTURES=1`, cli, seeds, testkit), `content validate` (ok, the 5 arc warnings of before), `seeds check` (fresh), `scripts/repin.sh` (confirmed), web typecheck, lint and tests (engine pins included). WASM 8,513,301 bytes raw, 2,649,126 gzipped (the main checkout's build of today: 8,401,588); the budget is 9,961,472.

## Not done / follow-up

- Repeating gossip (§5's last row) has no action yet: gossip claims are recorded for FA4's notebook.
- A Lobbying argument naming a wrong broker is not offered (a small tell); a gossip line's text does not yet say the fact it claims.
- Effect sizes are placeholders (`talk_params.fallible`, the shapes' weights and `vote_scale`).
- Found on the way, not this task's: an ended ask's event can lose a cast member's name (`why_left`'s old-ask test fails on seeds 51 and 53 on the base too).
