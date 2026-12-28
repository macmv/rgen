# RGen climate database audit

Compared the live [climate assignments](https://mc.solnet.earth/rgen-view/climates/climates.json) and [biome catalog](https://mc.solnet.earth/rgen-view/climates/biomes.json) on 2026-12-28 with the Rust [composition table](../rgen/rgen-biome/src/table.rs) on `better-climates` at `3a219a8d`. The database contains 13 climates and 82 catalog records, including two climate-specific records named Mangrove Swamp.

## A. Missing or differently exposed biome options

| Database biome | What exists in Rust |
|---|---|
| Redwood Grove | No Redwood Grove builder. Six assigned Redwood slots use Lebanon Cedar Woodland or one of its variants. |
| Delta Meadow | No matching builder. The Mediterranean catalog lists it, but no database group assigns it. |
| Ice Shelf | No matching builder. Ice Cap uses `glacier_error`, a packed-ice implementation. The database leaves its group assignments empty. |
| Mountain Aspen | No exact-name builder. The corresponding slot uses `birch_aspen`, which places Aspen trees. This looks like a naming decision to confirm. |
| Open Plains | Implemented through five `open_plains_*` builders, including `open_plains_standard`. No bare `open_plains` option. |
| Salt Flats | Implemented through five `salt_flats_*` builders, including `salt_flats_standard`. No bare `salt_flats` option. |
| Arid Hills | The `arid_hills` builder exists but has no composition-table entry. The site lists the biome without assigning it to a group. |
| Lush Desert | The `lush_desert` builder exists but has no composition-table entry. Several geography-specific versions do appear in the table. |

## B. Every assigned slot with a different Rust name

Of 273 populated slots, 212 match the database display name after normalizing case, punctuation, and three spelling differences (Prarie/Prairie, Lavendar/Lavender, Costal/Coastal). Another 51 select a suffixed form of that biome, and 10 select a different base name. All 82 database records have empty explicit variant lists. A suffix is an identity difference in the selector. Some builders also change generation behavior, so the audit alone does not establish that they can be deleted.

Cells below compare corresponding ecoregion rows independently of their chance. For collapsed geography tables, assignments were expanded using their weights against the Rust Standard row intervals. Database IDs were resolved to their display names, so older IDs such as `banded-mesa` for Painted Mesa do not produce false positives.

### Sub-Arctic

| Database ecoregion | Geography | Database biome | Rust selection | Difference |
|---|---|---|---|---|
| Boreal Forest | Hills | Boreal Forest | `boreal_forest_hills` | Suffix |
| Northern Birch Woodland | River | Northern Birch Woodland | `northern_birch_woodland_river` | Suffix |

### Hot Desert

| Database ecoregion | Geography | Database biome | Rust selection | Difference |
|---|---|---|---|---|
| Open Dune | River | Open Dune | `open_dune_river` | Suffix |
| Open Dune | Canyon | Open Dune | `open_dune_canyon` | Suffix |
| Open Dune | Hills | Desert Mountain | `desert_mountain_hills` | Suffix |
| Open Dune | Beach | Open Dune | `open_dune_beach` | Suffix |
| Open Dune | Delta | Open Dune | `open_dune_delta` | Suffix |
| Green D. | River | Lush Desert | `lush_desert_river` | Suffix |
| Green D. | Canyon | Open Dune | `lush_desert_canyon` | Different name |
| Green D. | Hills | Desert Mountain | `desert_mountain_hills` | Suffix |
| Green D. | Mountains | Desert Mountain | `desert_mountain_scrub` | Suffix |
| Green D. | Beach | Lush Desert | `lush_desert_beach` | Suffix |
| Green D. | Delta | Lush Desert | `lush_desert_delta` | Suffix |
| Salt D. | Standard | Salt Flats | `salt_flats_standard` | Suffix |
| Salt D. | River | Salt Flats | `salt_flats_river` | Suffix |
| Salt D. | Canyon | Salt Flats | `salt_flats_canyon` | Suffix |
| Salt D. | Hills | Desert Mountain | `desert_mountain_hills_salt` | Suffix |
| Salt D. | Mountains | Desert Mountain | `desert_mountain_salt` | Suffix |
| Salt D. | Beach | Salt Flats | `salt_flats_beach` | Suffix |
| Salt D. | Delta | Salt Flats | `salt_flats_delta` | Suffix |

### Bad Lands

| Database ecoregion | Geography | Database biome | Rust selection | Difference |
|---|---|---|---|---|
| P. Mesa | River | Painted Mesa | `painted_mesa_river` | Suffix |
| P. Mesa | Beach | Painted Mesa | `painted_mesa_beach` | Suffix |
| P. Mesa | Delta | Painted Mesa | `painted_mesa_delta` | Suffix |
| D. Scrub | River | Red Scrubland | `red_scrubland_river` | Suffix |
| Dry Woods | River | Arid Woodland | `arid_woodland_river` | Suffix |

### Cool Temperate

| Database ecoregion | Geography | Database biome | Rust selection | Difference |
|---|---|---|---|---|
| Seasonal Woodland | Mountains | Conifer Woodland | `conifer_woodland_mountains` | Suffix |
| Conifer Woodland | River | Conifer Woodland | `conifer_woodland_river` | Suffix |
| Conifer Woodland | Hills | Conifer Woodland | `conifer_woodland_hills` | Suffix |
| Conifer Woodland | Mountains | Conifer Woodland | `conifer_woodland_mountains` | Suffix |
| Cragland | River | Conifer Woodland | `conifer_woodland_river` | Suffix |
| Bogland | River | Bogland | `bogland_river` | Suffix |
| Bogland | Canyon | Bogland | `conifer_woodland` | Different name |
| Bogland | Hills | Conifer Woodland | `conifer_woodland_hills` | Suffix |

### Warm Temperate

| Database ecoregion | Geography | Database biome | Rust selection | Difference |
|---|---|---|---|---|
| Woodland | River | Woodland | `woodland_river` | Suffix |
| Woodland | Beach | Woodland | `woodland_beach` | Suffix |
| Woodland | Delta | Cypress Swamp | `riparian_woodland` | Different name |
| Birch Woodland | River | Birch Woodland | `birch_woodland_river` | Suffix |
| Birch Woodland | Mountains | Mountain Aspen | `birch_aspen` | Different name |
| Birch Woodland | Beach | Birch Woodland | `birch_woodland_beach` | Suffix |
| Cherry Blossom | River | Cherry Blossom Grove | `cherry_blossom_grove_river` | Suffix |
| Cherry Blossom | Mountains | Cherry Blossom Grove | `cherry_blossom_grove_mountains` | Suffix |

### Mediterranean

| Database ecoregion | Geography | Database biome | Rust selection | Difference |
|---|---|---|---|---|
| Redwood | Standard | Redwood Grove | `lebanon_cedar_woodland` | Different name |
| Redwood | River | Redwood Grove | `lebanon_cedar_woodland_river` | Different name |
| Redwood | Canyon | Redwood Grove | `lebanon_cedar_woodland_canyon` | Different name |
| Redwood | Hills | Redwood Grove | `lebanon_cedar_woodland_hills` | Different name |
| Redwood | Mountains | Redwood Grove | `lebanon_cedar_woodland_mountains` | Different name |
| Redwood | Beach | Redwood Grove | `lebanon_cedar_woodland_beach` | Different name |
| Chaparral | River | Chaparral Flats | `chaparral_flats_river` | Suffix |
| Chaparral | Canyon | Chaparral Flats | `chaparral_flats_canyon` | Suffix |
| Chaparral | Hills | Chaparral Flats | `chaparral_flats_hills` | Suffix |
| Chaparral | Mountains | Chaparral Flats | `chaparral_flats_mountains` | Suffix |
| Plains | Standard | Open Plains | `open_plains_standard` | Suffix |
| Plains | River | Open Plains | `open_plains_river` | Suffix |
| Plains | Canyon | Open Plains | `open_plains_canyon` | Suffix |
| Plains | Hills | Open Plains | `open_plains_hills` | Suffix |
| Plains | Mountains | Open Plains | `open_plains_mountains` | Suffix |

### Mansoon

| Database ecoregion | Geography | Database biome | Rust selection | Difference |
|---|---|---|---|---|
| Monsoon Forest | River | Monsoon Forest | `monsoon_forest_river` | Suffix |
| Monsoon Forest | Hills | Monsoon Forest | `monsoon_forest_hills` | Suffix |
| Monsoon Parkland | River | Monsoon Forest | `monsoon_forest_river` | Suffix |
| Bamboo Woodland | River | Mixed Bamboo Woodland | `mixed_bamboo_woodland_river` | Suffix |
| Grassland | River | Monsoon Forest | `monsoon_forest_river` | Suffix |

Dry Temperate, Savanna, Wet Temperate, and Tropical have no row-name differences after normalization. See the Wet Temperate runtime override below.

## Runtime and coverage differences

- **Preview overrides.** With the branch defaults, Wet Temperate, Monsoon, and Sub-Arctic each return one concrete preview biome for all seven audited geographies. This masks 28 configured cells per climate, 84 total, overlapping some entries above. Wet Temperate and Monsoon use previews regardless of the working-climate toggle. Sub-Arctic uses its preview with the toggle enabled. See [lookup precedence](../rgen/rgen-biome/src/table.rs) and [defaults](../rgen/rgen-biome/src/feature.rs).
- **Warm Temperate weights.** Database → Rust: Woodland 55% → 65%, Birch Woodland 25% → 30%, Cherry Blossom 20% → 5%. The same generator roll can therefore select a different ecoregion even where the biome names agree.
- **Unspecified rows.** Ice Cap has seven empty assignments. Tundra has no database group or biome catalog record, while Rust assigns `tundra` in all seven geographies. Mediterranean has an empty, zero-weight D Group. These do not count as populated slot mismatches.
- **Geography scope.** The site defines Standard, River, Canyon, Hills, Mountain, Beach, and Delta. Rust also has Ocean and Mushroom Island, outside this comparison. The local editor fixture and its type-ahead suggestions were not used as the source of truth for generation.

### Additional options allowed by the website but unused by its groups

Each pair below is enabled on a biome’s geographic-coverage card, yet no group in that same website climate assigns that biome ID to that geography. These are available design choices, separate from the populated-slot mismatches above.

| Climate | Database biome | Enabled but unassigned geographies |
|---|---|---|
| Mediterranean | Redwood Grove | Delta |
| Mediterranean | Chaparral Flats | Beach, Delta |
| Mediterranean | Open Plains | Beach, Delta |
| Mediterranean | Costal Dunes | Delta |
| Mediterranean | Delta Meadow | Delta |
| BadLands | Red Scrubland | Hills, Mountains, Beach |
| BadLands | Arid Hills | Mountains, Hills |
| HotDesert | Lush Desert | Canyon, Standard |
| CoolTemperate | Rocky Highlands | Hills |
