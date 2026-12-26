# One save format until launch

**Date:** 2026-12-26
**Status:** Done.

The owner asked for the code that upgraded old saves to go: the game has not launched. The decision is [DEC-118](../../design/decisions/DEC-118.md).

- **Removed:** the chain of upgrade steps (save formats v9 to v68, about 1,650 lines), what the engine did on load only for old saves (outlets, the player's ledger, people for politicians, industries and plants, named people), an event type and two ledger entries that only old saves held, the eight recorded saves and the tests of the steps.
- **An older save** is refused by its number before its contents are read. The title screen lists such a run, says "Made in an earlier version of Mandate. This version can't open it." and offers no "Continue"; it can be exported or deleted. Importing one says the same.
- **Kept:** loading a save of the current format after the content changed (DEC-074).
- **Tests rewritten for today's game**, where they had leaned on an old save: a campaign saved midway holds its election as the unsaved game does; a law that passes keeps its estimate; everything recorded in a year names known causes; every older and newer version is refused by its number.
- `SAVE_FORMAT_VERSION` is 69.
