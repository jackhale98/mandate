# A hidden storyline is told nowhere until it is known

**Date:** 2026-12-23
**Status:** done: item 5 of `docs/development/AUDIT_2026-12-23.md` §1.

- **What leaked.** The storyline sheet, the Story tab and the career card kept a hidden stage from a player who had not learned of it. Four other surfaces did not:
  - the Overview's recent developments told the stage's own line ("… { $suspect } signed for them");
  - a night's recap and a skip's summary announced the story as it was raised, and a scheme's ending in a hidden stage;
  - "Why?" answered for a hidden stage, and walked into one from what it led to.
- **One rule.** `mandate_protocol::arcs::event_known`: a step in a hidden stage reads only to a player who knows the run in detail (a scheme's, who knows the schemer's plans), or who took it themself; a story's raising, once they know the story. The Overview and "Why?" (`why::hidden`, `why::askable`) ask it. A chain passes through a hidden step to what lay behind it, as it does through the director's.
- **Summaries** (`mandate-sim/src/skip.rs`): a raising is told only if the run is in the open (or ended there), an ending in a hidden stage only to a player who knew the scheme.
- **Not changed:** a story that breaks later is told from the break on; nothing says then that it had begun before.
- **Tests.** `crates/mandate-wasm/tests/hidden_stories.rs`: every surface before and after the player learns of the missing money, a skip over its raising, and three idle games. Each fails with its part of the fix removed.
