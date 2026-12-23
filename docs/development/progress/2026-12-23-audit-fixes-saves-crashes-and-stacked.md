# Audit fixes: saves, crashes and stacked laws

**Date:** 2026-12-23
**Status:** done: items 1, 2, 3, 4 and 6 of `docs/development/AUDIT_2026-12-23.md` §1. Item 5 (hidden storylines in the Overview) and the rest of the audit are open.

## Saves (web)
- **Two tabs.** `SaveStore.putRun(record, onto)` writes only if the stored run is still at the revision this tab last stored, in one transaction. A tab left behind is told so and can open the latest save. It writes nothing.
- **A save the device refuses.** `gameStore` `save()` no longer throws: what the engine did is shown, a bar says the game is not being saved, and every action tries again. The player can keep a copy as a run file, which needs no browser storage. "Save & quit" asks before losing anything unsaved, and leaves at once when nothing is.
- Error bars lie over the top of the screen, out of the page's flow, so they never push End turn away.

## Crashes (web)
- `components/ErrorBoundary.tsx` round each screen, and round the street on its own: when the street's chunk does not load, the rest of the game still works.
- A worker that dies outside a request (`onerror`) now fails what is waiting. The banner says the engine stopped and offers a reload.

## One law of a kind at a time (engine)
- **Rule.** A law passed again replaces the one in force. Before, the player's laws added up without limit, while other politicians never proposed a law already in force (`npc.rs`, `policy/tabled.rs`). "The same law" is one template in one jurisdiction, or two bills of one proposal.
- **Why replace, not refuse.** There is no repeal, so refusing would leave a permanent law unchangeable.
- **No gap, no double cost.** The old law runs until the new one is funded and starts (`policy::supersede`). The town pays for one of them, and the new law has at least the old one's money, so asking for more never delivers less. The programme starts from what the old law delivered, so raising a level neither dips nor skips its ramp. A work being built goes on under the new law.
- The old law ends as `repealed`, shown as "Replaced by a newer law". A bill that would replace a law says so (`BillView.replaces`). Its estimate is still for the whole new law, and the text says that.
- Saves that already hold stacked laws come down to the latest within two months. No save format change.

## Labour supply (engine)
- The labour force was compared with last month's figure without the laws' `labour_supply` effect on one side only, so each month grew service, public and building capacity by the whole effect. Both sides now read `economy::labour_supplied`.
- This moves outcomes in towns with a hardship fund, a stipend or longer clinic hours.

## Tests
- `crates/mandate-worldgen/tests/one_law.rs`, `crates/mandate-save/tests/policy_families.rs` (a proposal passed again).
- `web/src/state/saving.test.ts`, `web/src/components/ErrorBoundary.test.tsx`, `web/src/persistence/indexedDbStore.test.ts`, `web/src/engine/client.test.ts`, `web/e2e/save-safety.spec.ts`.
