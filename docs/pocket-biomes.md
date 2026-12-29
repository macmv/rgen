# Pocket biomes

**Status — proposed and untested.** A pocket is a localized feature within a parent ecoregion. The parent controls which pockets can appear, how often a site produces one, and how large each kind of pocket typically grows.

## Ecoregions and geography

Woodland keeps its identity where flat ground gives way to hills. Its Hills variant might expose more stone or change the tree mix. Under the proposed authoring model, Woodland supplies a base definition that each geography can reuse. An author adds an override only for features that change with the geography.

| Pocket behavior | Example | What changes inside the footprint |
| --- | --- | --- |
| Ecoregion pocket | Aspen Woodland inside Birch Woodland | Aspen becomes the local ecoregion. Its base definition and geography variants supply the surface, subsurface, vegetation, and vanilla biome assignment. A single Aspen pocket can extend onto hills and use an Aspen riverbank variant where it reaches a river. |
| Vegetation pocket | Open Meadow inside Oak Forest | The meadow replaces the host’s trees and plants. The host still supplies the geography, terrain, surface, subsurface, and vanilla biome assignment, including tint. How other decorations are inherited or replaced is an open question. |

The original proposal also described a geography-restricted **biome pocket**, such as Flower Mountain inside Oak Forest. The working idea folds this case into the ecoregion pocket. The parent can allow Flower Mountain only on Hills and Mountains, and Flower Mountain can use one definition for both. **Eligibility** determines where the pocket may appear. A **geography variant** determines how the target behaves once it appears there.

## Chance, size, and placement

Each parent ecoregion can list up to **seven pocket rules** across both behaviors. Each rule names a reusable target and gives it a **chance per candidate site**, a **typical diameter in blocks**, and any geography restrictions. Seven counts the types available to the parent. A large forest can contain many occurrences of the same type.

| Example forest rule | Chance per site | Typical diameter |
| --- | ---: | ---: |
| Clearing | 15% | 48 blocks |
| Grove | 8% | 64 blocks |
| Bog | 2% | 32 blocks |

One roll selects at most one pocket at each site. In this example, the remaining 75% leaves ordinary forest. Increasing a grove’s diameter increases its footprint while keeping its selection chance at 8%. Site spacing affects how far a player travels between opportunities to encounter a pocket. Measuring coverage in the viewer would show how these settings play out on the ground.

The proposed placement method scatters centers using the world seed and gently varies each pocket’s edge with noise. Generate the footprint first, then check the parent ecoregion and geography at each location inside it. A meadow eligible on both Standard and Hills can cross a ridge as one clearing. A hills-only pocket reaching a valley leaves the valley floor as ordinary forest. The same clipping rule applies at the parent ecoregion’s edge. Clipped locations keep their host without another pocket roll.

## First experiment

Try Open Meadow inside a wooded ecoregion and allow it on Standard and Hills. Walk across a clearing that spans both geographies. Check whether the clearing continues across the slope, whether host trees disappear where intended, and whether the hillside keeps its soil and tint. Visit several clearings to judge two things separately: the distance between clearings and the distance across each one.

## Questions to revisit

- What site spacing gives the desired encounter frequency?
- How much should individual diameters and outlines vary? Is a typical diameter enough for authors, or would some pockets benefit from a range?
- Which pocket wins where footprints from neighboring sites overlap?
- Which decorations should a vegetation pocket inherit, suppress, or replace?
- Should an ecoregion pocket eventually be able to host pockets of its own? The proposed first experiment keeps nesting one level deep.
