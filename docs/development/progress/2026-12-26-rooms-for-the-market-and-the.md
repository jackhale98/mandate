# Rooms for the market and the rest

**Date:** 2026-12-26
**Status:** Done (the owner's review of the art is open).

The owner asked for indoors at the places that had none, "like the market". Seven new rooms: the market hall, the hotel, the university, the tech campus, the public gallery of the regional assembly and the parliament, the executive residence and the back room. Details and limits: [PIXEL_ART_TOOL.md, round 11](../../design/research/PIXEL_ART_TOOL.md).

- **What is done where:** deals at a market table, the town's talk at the tea stall, market day at the stalls; a fundraising dinner in the hotel's function room and a word with its manager at the desk; the gallery at its rail; cards in the back room.
- **Rooms that existed:** digging into what you have heard and casework can now be done inside, not only from the list. In a busy town hall, window 2 and the forms counter could be cut off by a visitor; fixed, and tested for every room.
- **Not reachable yet:** the university, the tech campus, the parliament and the executive residence stand in cities, where no career starts.
- **Speed:** the first dressing of a town (parked cars, flowers, flocks: round 10) took 40 ms for the largest capital. It takes 22 ms now, with the same towns to the cell; drawing it again takes 1 to 2 ms.
- **Found by the browser tests:** after a line about a kept promise, a screen reader was read a raw name ("A meeting in {$asker_hood}: I said it, and I did it."). The command's result now has the ask's own words.
- **Two tests that failed one time in five** waited for the wrong thing: a tap in the same frame as a camera jump (`web/e2e/street.ts`), and a click on an answer already given. They passed 15 of 15 and 10 of 10 after.
