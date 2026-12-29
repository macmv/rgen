# Climate Planning

Work through the climates in key order. For each climate, decide which ecoregions belong, map their geographies to existing biome builders where they fit, then settle the percentages. An ecoregion shared by two climates keeps its geography assignments and can have a different percentage in each.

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

## B · Tundra

Keep all four planned ecoregions. All four need biome work. The old Tundra builder places snow over dirt across all seven land geographies.

| Ecoregion | Implementation status | Design direction |
| --- | --- | --- |
| Lichen Tundra | Not started | The main open tundra landscape, with visible lichen. |
| Dwarf Birch Tundra | Not started | Low birch scrub distinguishes it from open tundra and taller boreal woodland. |
| Frost Barrens | Not started | The old Tundra surface is a possible starting point for this biome. |
| Open Boreal | Existing builder needs work | Share the sparse woodland definition with Subarctic. |

The JSON draft gives each ecoregion 25%. The proposed mix favors Lichen Tundra and makes Open Boreal the rarest. Exact percentages and whether Open Boreal should follow the Subarctic boundary remain open.

[Old Tundra builder](../rgen/rgen-biome/src/biome/tundra.rs) · [Open Boreal builder](../rgen/rgen-biome/src/biome/sub_arctic.rs)

## C · Subarctic

| Ecoregion | Old Rust share | Current JSON share |
| --- | ---: | ---: |
| Boreal Forest | 55% | 45% |
| Northern Birch Woodland | 25% | 25% |
| Open Boreal | 15% | 15% |
| Larch Taiga | — | 10% |
| Muskeg | 5% | 5% |

The four returning ecoregions carry forward their Rust geography assignments. Open Boreal shares its definition with Tundra. Larch Taiga needs a dedicated builder. Muskeg currently has two roles: it occurs as a standalone ecoregion and supplies the delta biome for all four returning ecoregions.

**Deferred pocket review.** Subarctic is a good candidate for a future review of pockets. The recommendation is to remove Muskeg and Open Boreal from the standalone Subarctic mix and have them occur as pockets. Some aspects of Northern Birch Woodland may also suit pockets; which aspects to move remains open. The percentages above describe the current mix. Pocket placement and any redistribution of those percentages are deferred.

## D · Cold Desert

Keep Cold Desert and both planned ecoregions, **Gravel Desert** and **Cold Steppe**. The current draft gives each a 50% share.

**Design reservation.** Cold Desert feels bleak. Its place in the climate table is still worth keeping because it gives players a stretch of cold, dry country between warm, dry prairie and tundra. An occasional direct prairie-to-tundra transition is fine.

**Implementation status.** Cold Desert is new to the JSON. The Rust generator has no Cold Desert composition, and neither Gravel Desert nor Cold Steppe has a dedicated biome builder or a geography assignment in the JSON.

[Cold Desert definition](../rgen/climates.json) · [Rust climate compositions](../rgen/rgen-biome/src/table.rs)

Next climate for review is **E · Dry Temperate**.
