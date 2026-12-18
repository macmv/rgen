# Village prototype for Forge 1.12.2

The first playable layout has a short street, two RGen houses and a reserved lot for a third-party building. A player found both the two-house layout and a village with an Immersive Engineering engineer’s house in the local test pack. The latest build adds colored concrete so we can measure lots in newly generated terrain.

## How a village is generated

1. With map features enabled, Java selects one candidate chunk in each 32 × 32 chunk region using the world seed. Rust checks the site at the candidate chunk’s center. It accepts Standard, Hills and River geography when ground exists at or above Y 64 and every column in the proposed footprints is within two blocks of the center’s ground height. Java also checks whether any chunk needed for a new start has already generated.
2. Rust returns four inclusive bounding boxes in a fixed order. Java saves a Forge structure start. When generating an intersecting chunk, the Rust renderer writes the street, RGen houses, foundations and lot floors into the chunk primer. During population, each RGen house attempts to spawn one villager and records success.
3. Forge handles population of an accepted native building. RGen passes the actual village generation result into Forge’s population events. Village lookup, containment checks and structure recreation use the same generator. If another mod replaces the village generator through Forge, that generator takes ownership.

[Site selection and layout](../rgen/rgen-biome/src/village_prototype.rs) · [Forge structure start and pieces](../common/src/main/java/net/macmv/rgen/world/RGenVillageGenerator.java) · [Chunk generation and population](../common/src/main/java/net/macmv/rgen/world/RGenChunkGenerator.java)

## Where size and color come from

All coordinates below are relative to the village anchor. Both ends of each range are included.

| Piece | Footprint | Placement |
| --- | --- | --- |
| Street | 17 × 3 | X −8 through +8, Z 0 through +2. Grass path. |
| Two RGen houses | One template footprint each, currently 5 × 6 | Start at X −7 and +2, both at Z +3. The planner reads width, height and depth from the templates. |
| External lot | 17 × 13 | X −8 through +8, Z −13 through −1. The installed IE house occupies 11 × 9 of this lot when selected. |

Each house lot and the entire external lot get one of the 16 vanilla concrete colors at floor level. A separate random generator seeded from the world seed and village chunk keeps colors repeatable without changing the building selection. Colors can repeat. The external floor piece is added after IE’s collision check so it can mark both occupied and empty lots.

Village spacing controls how often sites are tried. To change the number of buildings, update the Rust layout and Java’s four-box contract together. Larger layouts also need a wider chunk-render search because the current renderer looks only one chunk away from the start. The two house designs live in the [building template directory](../rgen/rgen-biome/src/structure/village/building).

## Mod compatibility and saved data

Java asks Forge for registered village pieces at village size zero. The prototype explicitly accepts IE’s engineer’s house. IE can return a building limit of zero or one at this size. When eligible, RGen passes a north-facing corner three blocks in from the lot’s west edge. It accepts the returned component if it fits horizontally and clears the other pieces. The native IE component retains responsibility for its contents and behavior.

Forge stores starts and children in the world’s **data/RGenVillage1.dat**. Each RGen piece persists its bounding box, kind, successful resident spawn flag and optional floor color. The latest version saves the external lot as a floor piece even when IE skips the house. Earlier saves lack this extra piece and color field. Existing terrain keeps its original appearance.

Testing with the larger pack also exposed a native registry import crash. Some modded block states have more than eight named properties. The owned property map now grows to hold the full set and keeps keys sorted. The compact map used for RGen-authored states is unchanged. [Property map](../rgen/rgen-base/src/prop.rs) · [Registry import](../rgen/rgen-jni-impl/src/info.rs)

## What we verified

- The local 1.12.2 build and MultiMC install succeeded. With the registry fix, the 16-mod instance loaded the test world, accepted the player and saved chunks.
- The player saw two RGen houses and later found an IE house. Inspection of five saved starts before the floor change found one native IE house and four starts containing only the street and two RGen houses. That small sample demonstrates both outcomes. It does not establish a spawn rate.
- The concrete-floor build passed the local build workflow. In-game inspection of the new colors, especially across chunk edges and around an occupied IE lot, is still pending.
- Seeing plague doctors in a village confirms their presence. It does not identify which mod spawned those particular entities or demonstrate support for another mod’s building generator.

## Next work

1. **Verify the diagnostic floors.** Use fresh terrain, locate several villages and inspect an empty and an occupied external lot. Count the 17 × 13 bounds, inspect chunk seams and door access, then reload the world and check the colors and residents.
2. **Generalize external building selection.** Replace the IE class-name filter with selection from registered Forge contributions. Respect weights and per-village limits, validate the actual returned bounds and account for pieces that create children. Record why a candidate was skipped so a zero limit, a collision and a poor terrain fit are distinguishable.
3. **Allow variable village sizes.** Replace the fixed box count with a versioned list describing roads, buildings and available lots. Keep Rust responsible for terrain checks and layout. Size lots for the selected buildings and expand the render search to cover the accepted footprint. Preserve old starts on reload.
4. **Broaden layouts and test compatibility.** Add road and building variation, then climate- and geography-specific layouts. Test Actually Additions, Forestry, ToroQuest, Railcraft, Rats and Waystones individually against their normal village behavior. Check native building contents, inhabitants and interactions in addition to visual placement.
5. **Repeat persistence and generation checks.** Compare the same seed under different chunk generation orders, restart with partially generated villages, and exercise village lookup, disabled map features and a replacement Forge generator. Compare old and new saves before making a larger layout the default.
