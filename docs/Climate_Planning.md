# Climate Planning

## WIP and temporary biome checklist

### Temporary ecoregions

Each uses one interim surface across all seven land geographies.

- [ ] **Lichen Tundra** (Tundra) — add visible lichen to the open tundra surface.
- [ ] **Dwarf Birch Tundra** (Tundra) — add low birch scrub.
- [ ] **Frost Barrens** (Tundra) — design its terrain and ground cover. It currently uses the old snow-over-dirt Tundra builder.
- [ ] **Larch Taiga** (Subarctic) — build the larch canopy over the existing podzol surface.
- [ ] **Gravel Desert** (Cold Desert) — develop its geography variants from the gravel-over-stone surface.
- [ ] **Cold Steppe** (Cold Desert) — develop the steppe terrain and revisit Rocky Steppe as a possible standard biome.
- [ ] **Cork Oak Parkland** (Mediterranean) — add cork oak vegetation.
- [ ] **Cypress Woodland** (Humid Subtropical) — add cypress woodland vegetation to the peat surface.
- [ ] **Longleaf Pine Savanna** (Humid Subtropical) — build the pine savanna vegetation and geography variants.
- [ ] **Evergreen Broadleaf Forest** (Humid Subtropical) — build the broadleaf canopy and geography variants.

### Partly built ecoregions

- [ ] **Glacier** (Ice Cap) — define the elevation bands and watershed conditions that select glacier variants. The packed-ice surface already generates.
- [ ] **Open Boreal** (Tundra and Subarctic) — review the existing sparse woodland for its Tundra role before changing the shared builder.
- [ ] **Heather Moorland** (Cool Temperate) — develop the standard and river moorland. Both currently use a plain grass surface.
- [ ] **Old Growth** (Wet Temperate) — add the dark oak forest to the grass-over-dirt surface.
- [ ] **Cedar Woodland** (Wet Temperate) — add the wet cedar forest to the grass-over-dirt surface.
- [ ] **Mossy Woodland** (Wet Temperate) — add woodland trees and moss cover.
- [ ] **Fungal Woodland** (Wet Temperate) — decide what to add beyond the existing mycelium and brown mushroom carpet.

### Geography-specific biomes

- [ ] **Fen** (Heather Moorland canyons) — develop the wetland beyond its temporary peat surface.
- [ ] **Montane Mountain** and **Wet Cedar Mountain** (Wet Temperate mountains) — develop the two mountain variants. Both currently use grass over dirt.
- [ ] **Driftwood Coast** (Wet Temperate beaches) — develop the coast beyond its sand surface.
- [ ] **Swamp** and **Cedar Swamp** (Wet Temperate deltas) — develop the two swamp variants. Both currently use grass over dirt.

[Interim surface builders](../rgen/rgen-biome/src/biome/temporary.rs) · [Ice Cap builder](../rgen/rgen-biome/src/biome/ice_cap.rs) · [Wet Temperate builders](../rgen/rgen-biome/src/biome/wet_temperate.rs)

## How climate planning works

Work through the climates in key order. For each climate, decide which ecoregions belong, map their geographies to existing biome builders where they fit, then settle the percentages. An ecoregion shared by two climates keeps its geography assignments and can have a different percentage in each.

The editor, game generator, and Rust viewer use the project climate JSON. Rust supplies each named biome builder. The generator reads a snapshot at startup. Set `RGEN_CLIMATES_PATH` to choose a specific file. In a repository checkout it finds the project file; packaged builds include a copy for installations without one. Reload the process after submitting changes.

Temperature selects a column. Relative humidity (0–1) is multiplied by that column’s rounded Magnus ceiling before selecting a row. At the default curve, maximum humidity reaches row 2 in the coldest column and row 15 in the hottest. Empty cells use the nearest populated row in the same column. Only weighted ecoregions participate in generation. Missing geography variants use the ecoregion’s standard assignment.

## Ecoregions side by side

The old column follows the Rust standard-terrain rows. The new column lists the weighted ecoregions currently in the project JSON. Earlier drafts and proposed changes are discussed below.

| Climate | Old RGen | New JSON |
| --- | --- | --- |
| A · Ice Cap | One ice biome (`glacier_error`) | Glacier |
| B · Polar Tundra | No separate climate | Frost Barrens |
| C · Tundra | One Tundra biome | Lichen Tundra, Dwarf Birch Tundra, Frost Barrens, Open Boreal |
| D · Subarctic | Boreal Forest, Northern Birch Woodland, Open Boreal, Muskeg | Boreal Forest, Northern Birch Woodland, Open Boreal, Larch Taiga, Muskeg |
| E · Cold Desert | No such climate | Gravel Desert, Cold Steppe |
| F · Dry Temperate | Prairie, Shrub Steppe, Open Conifer Woodland, Charred Woodland | Prairie, Shrub Steppe, Open Conifer Woodland |
| G · Cool Temperate | Seasonal Woodland, Conifer Woodland, Craglands, Bogland | Seasonal Woodland, Conifer Woodland, Heather Moorland |
| H · Warm Temperate | Woodland, Birch Woodland, Cherry Blossom Grove | Woodland, Birch Woodland, Cherry Blossom, Open Plains |
| I · Wet Temperate | Dark Oak Forest, Wet Cedar Woodland, Mossy Woodland, Fungal Growth | Old Growth, Cedar Woodland, Mossy Woodland, Fungal Woodland |
| J · Mediterranean | Chaparral Flats, Open Plains, Lebanon Cedar Woodland | Chaparral, Open Plains, Lebanon Cedar Woodland, Cork Oak Parkland |
| K · Hot Desert | Hot Desert: Open Dune, Green Desert, Salt Desert. Badlands: Painted Mesa, Red Scrubland, Arid Woodland | Open Dune, Salt Flats, Painted Mesa, Desert Scrub, Arid Woodland |
| L · Humid Subtropical | No such climate | Cypress Woodland, Longleaf Pine Savanna, Evergreen Broadleaf Forest, Bamboo Woodland |
| M · Dry Tropical | Open Savanna, Wooded Savanna, Savanna Scrub | Open Savanna, Wooded Savanna, Savanna Scrub, Monsoon Parkland |
| N · Tropical Monsoon | Monsoon Forest, Monsoon Parkland, Mixed Bamboo Woodland, Elephant Grassland | Monsoon Forest, Monsoon Parkland, Bamboo Woodland, Elephant Grassland |
| O · Wet Tropical | Rainforest, Mangrove Rainforest, Jungle Thicket, Bamboo Forest | Rainforest, Mangrove Rainforest, Jungle Thicket, Bamboo Forest |

## A · Ice Cap

Ice Cap is the climate for glaciers. It has one ecoregion, **Glacier (100%)**. All seven land geographies currently use the existing packed-ice builder, `glacier_error`.

The design follows the mesa example: elevation should influence which biome appears within Glacier. For glaciers, the watershed should also influence that choice. The elevation bands, watershed conditions, and biome variants are still to be designed.

**Open question.** Should the Ice Spikes biome occur in Ice Cap or Tundra? Its placement is still undecided.

### Earlier ecoregions

The previous JSON draft split Ice Cap evenly. The original Rust table used a single builder across Ice Cap.

| Earlier ecoregion | Draft share | Earlier plan |
| --- | ---: | --- |
| Ice Sheet | 50% | Used packed ice across all seven land geographies. Glacier carries this assignment forward. |
| Glacial Barrens | 50% | Had no assigned builder. Exposed stone and gravel with patches of snow was discussed as a possible surface. |

[Climate definitions](../rgen/climates.json) · [Old climate tables](../rgen/rgen-biome/src/table.rs) · [Ice Cap builder](../rgen/rgen-biome/src/biome/ice_cap.rs)

## B · Polar Tundra

Polar Tundra uses Frost Barrens at 100%.

## C · Tundra

Keep all four planned ecoregions. All four need biome work. The old Tundra builder places snow over dirt across all seven land geographies.

| Ecoregion | Implementation status | Design direction |
| --- | --- | --- |
| Lichen Tundra | Temporary surface | The main open tundra landscape, with visible lichen. |
| Dwarf Birch Tundra | Temporary surface | Low birch scrub distinguishes it from open tundra and taller boreal woodland. |
| Frost Barrens | Temporary surface | Uses the old Tundra surface for now. |
| Open Boreal | Existing builder needs work | Share the sparse woodland definition with Subarctic. |

The JSON draft gives each ecoregion 25%. The proposed mix favors Lichen Tundra and makes Open Boreal the rarest. Exact percentages and whether Open Boreal should follow the Subarctic boundary remain open.

[Old Tundra builder](../rgen/rgen-biome/src/biome/tundra.rs) · [Open Boreal builder](../rgen/rgen-biome/src/biome/sub_arctic.rs)

## D · Subarctic

| Ecoregion | Old Rust share | Current JSON share |
| --- | ---: | ---: |
| Boreal Forest | 55% | 45% |
| Northern Birch Woodland | 25% | 25% |
| Open Boreal | 15% | 15% |
| Larch Taiga | — | 10% |
| Muskeg | 5% | 5% |

The four returning ecoregions carry forward their Rust geography assignments. Open Boreal shares its definition with Tundra. Larch Taiga has a temporary surface and needs its larch canopy. Muskeg currently has two roles: it occurs as a standalone ecoregion and supplies the delta biome for all four returning ecoregions.

**Deferred pocket review.** Subarctic is a good candidate for a future review of pockets. The recommendation is to remove Muskeg and Open Boreal from the standalone Subarctic mix and have them occur as pockets. Some aspects of Northern Birch Woodland may also suit pockets; which aspects to move remains open. The percentages above describe the current mix. Pocket placement and any redistribution of those percentages are deferred.

## E · Cold Desert

Keep Cold Desert and both planned ecoregions, **Gravel Desert** and **Cold Steppe**. The current draft gives each a 50% share.

**Design reservation.** Cold Desert feels bleak. Its place in the climate table is still worth keeping because it gives players a stretch of cold, dry country between warm, dry prairie and tundra. An occasional direct prairie-to-tundra transition is fine.

**Implementation status.** Cold Desert is new to the JSON. The JSON assigns a temporary builder to each of Gravel Desert and Cold Steppe.

[Cold Desert definition](../rgen/climates.json) · [Rust climate compositions](../rgen/rgen-biome/src/table.rs)

**Deferred builder idea.** Consider using Dry Temperate’s Rocky Steppe mountain biome as the standard biome for Cold Steppe in Cold Desert. Revisit this when designing Cold Steppe.

## F · Dry Temperate

| Ecoregion | Old RGen | New JSON |
| --- | ---: | ---: |
| Prairie | 45% | 34% |
| Shrub Steppe | 30% | 33% |
| Open Conifer Woodland | 20% | 33% |
| Charred Woodland | 5% | Removed from the standalone mix |

Exclude Painted Mesa from Dry Temperate, including its also-eligible list.

**Deferred pocket idea.** Charred Woodland could become a burned-out forest pocket. Its range is open: Dry Temperate alone, or both Dry Temperate and Warm Temperate.

## G · Cool Temperate

Old RGen used Seasonal Woodland (45%), Conifer Woodland (30%), Craglands (20%), and Bogland (5%). The new mix uses Seasonal Woodland, Conifer Woodland, and Heather Moorland. Their provisional shares are 34%, 33%, and 33%, preserving the draft’s equal weighting to the nearest whole percent.

| Geography | Seasonal Woodland | Conifer Woodland | Heather Moorland |
| --- | --- | --- | --- |
| Standard | Seasonal Woodland | Conifer Woodland | Heather Moorland |
| River | Seasonal Woodland | Conifer Woodland | Heather Moorland |
| Canyon | Seasonal Woodland | Conifer Woodland | Fen |
| Hills | Seasonal Woodland | Conifer Woodland | Craglands |
| Mountain | Conifer Woodland | Conifer Woodland | Rocky Highlands |
| Beach | Windswept Beach | Windswept Beach | Rocky Shore |
| Delta | Bog | Bog | Bog |

The Conifer Woodland assignments use the existing geography-qualified builders for rivers, hills, and mountains. Heather Moorland and Fen use interim surface builders. Bogland and Craglands are candidates for future pockets. Craglands also continues as the hills biome within Heather Moorland.

## H · Warm Temperate

| Ecoregion | Old RGen | Current JSON | Planning mix |
| --- | ---: | ---: | ---: |
| Woodland | 65% | 25% | 45% |
| Birch Woodland | 30% | 25% | 30% |
| Cherry Blossom | 5% | 25% | 5% |
| Open Plains | Absent | 25% | 20% |

Redwood Grove appeared on Warm Temperate’s earlier eligibility list. It was removed during review and is recorded here for reference. The JSON geography assignments carry forward the old woodland rows and share the Mediterranean Open Plains row, including Open Plains in canyons.

### Open questions

- Should Cherry Blossom become a pocket, occur only in mountains, or become a spring-themed biome?
- Should cedar appear in pockets or have its own ecoregion?
- Should Aspen become a pocket and Birch Woodland return to all birch? The old Rust mountain row uses Birch Aspen. This idea is deferred.

## I · Wet Temperate

All four Wet Temperate ecoregions are **WIP** and already participate in generation.

| Ecoregion | Standard biome | Share | Current RGen implementation |
| --- | --- | ---: | --- |
| Old Growth | Dark Oak Forest | 45% | Grass over dirt. The builder has no dark oak tree placer. |
| Cedar Woodland | Wet Cedar Woodland | 20% | Grass over dirt. The builder has no cedar tree placer. |
| Mossy Woodland | Mossy Woodland | 33% | Grass over dirt. The builder has no moss or tree placer. |
| Fungal Woodland | Fungal Growth | 2% | Mycelium with clumps of brown mushroom carpet. This builder runs across all seven land geographies. |

[Wet Temperate builders](../rgen/rgen-biome/src/biome/wet_temperate.rs)

All four ecoregions use their old RGen geography assignments. Redwood Grove appeared in the earlier Wet Temperate draft.

### Open questions

- Would Cedar Woodland and Redwood Grove produce distinct enough forests to warrant separate ecoregions? Compare their planned canopies and understories.
- Is Fungal Woodland too rare at 2%? That weight controls selection within Wet Temperate. It does not specify an individual woodland’s dimensions. Should it occur more often here, or should fungal landscapes have their own climate with a place in the climate table?

## J · Mediterranean

| Ecoregion | Old RGen | Current JSON |
| --- | ---: | ---: |
| Chaparral | 45% as Chaparral Flats | 40% |
| Open Plains | 35% | 30% |
| Lebanon Cedar Woodland | 20% | 20% |
| Cork Oak Parkland | Absent | 10% |

Keep the full Lebanon Cedar Woodland name for the Mediterranean ecoregion and biome. The three returning ecoregions use their old geography assignments. Open Plains shares its definition with Warm Temperate.

**Builder work.** Cork Oak Parkland has a temporary surface and needs its oak vegetation. Its 10% share comes equally from Chaparral and Open Plains relative to the old mix.

Redwood Grove appeared in the earlier Mediterranean draft. A coastal redwood forest remains an idea for later discussion.

## K · Hot Desert

**BADLANDS AND DESERT REVIEW IS DEEPLY NEEDED. THESE BIOMES NEED TO BE REDONE.**

| Ecoregion | Old Hot Desert | Old Badlands | Current JSON |
| --- | ---: | ---: | ---: |
| Open Dune | 80% | — | 20% |
| Salt Flats | 10% as Salt Desert | — | 20% |
| Green Desert | 10% | — | Outside the mix |
| Painted Mesa | — | 50% | 20% |
| Desert Scrub | — | 30% as Red Scrubland | 20% |
| Arid Woodland | — | 20% | 20% |

The equal shares are provisional. Joshua Tree Woodland was dropped. The five retained ecoregions carry forward their old geography assignments as a starting point for redesign.

**Pocket and watershed review.** Explore both Green Desert and Salt Flats as pockets and as effects of the watershed. In particular, consider whether the path of salt runoff and where it collects should determine where salt flats form. Old Green Desert shared the Open Dune surface but had lush river, beach, and delta variants. Revisit those water-linked features alongside the salt runoff design. Salt Flats stays in the standalone mix during this review.

## L · Humid Subtropical

Keep all four ecoregions at their current 25% shares. Old RGen has no Humid Subtropical composition.

| Ecoregion | Share | Rust builder status |
| --- | ---: | --- |
| Cypress Woodland | 25% | Temporary woodland surface. Warm Temperate’s Cypress Swamp delta builder currently sets a grass and dirt surface. |
| Longleaf Pine Savanna | 25% | Temporary surface; vegetation and geography variants are pending. |
| Evergreen Broadleaf Forest | 25% | Temporary surface; vegetation and geography variants are pending. |
| Bamboo Woodland | 25% | Monsoon’s Mixed Bamboo Woodland already has standard and river builders available for reuse. |

[Cypress Swamp builder](../rgen/rgen-biome/src/biome/warm_temperate.rs) · [Mixed Bamboo Woodland builders](../rgen/rgen-biome/src/biome/monsoon.rs)

## M · Dry Tropical

| Ecoregion | Old RGen (Savanna) | New JSON |
| --- | ---: | ---: |
| Open Savanna | 45% | 40% |
| Wooded Savanna | 30% | 30% |
| Savanna Scrub | 25% | 20% |
| Monsoon Parkland | Absent | 10% |

The three savanna ecoregions retain their seven geography assignments, including Riparian Savanna Woodland along rivers, Rocky Scrubland on mountains, and Flooded Savanna in deltas. Monsoon Parkland shares its definition with Tropical Monsoon. Its rivers use Monsoon Forest (river), its mountains use Grassy Highlands, and its deltas use Floodplain. Its 10% share applies throughout Dry Tropical.

## N · Tropical Monsoon

| Ecoregion | Old RGen | New JSON |
| --- | ---: | ---: |
| Monsoon Forest | 45% | 45% |
| Monsoon Parkland | 30% | 30% |
| Bamboo Woodland (Mixed Bamboo Woodland builder) | 15% | 15% |
| Elephant Grassland | 10% | 10% |

All four use their old Monsoon geography assignments. Monsoon Forest and Bamboo Woodland use Mangrove Swamp in deltas. Parkland and Elephant Grassland use Floodplain. Wooded Savanna remains listed as also eligible, with no assigned percentage.

## O · Wet Tropical

| Ecoregion | Old RGen | New JSON |
| --- | ---: | ---: |
| Rainforest | 30% | 45% |
| Mangrove Rainforest | 30% | 15% |
| Jungle Thicket | 25% | 25% |
| Bamboo Forest | 15% | 15% |

Bamboo Woodland is the only also-eligible ecoregion. Monsoon Forest was removed from Wet Tropical. The four weighted ecoregions retain their old land geography assignments. Rainforest and Mangrove Rainforest use the same builders across six geographies. In deltas, Rainforest uses Flooded Rainforest and Mangrove Rainforest uses Mangrove Swamp.
