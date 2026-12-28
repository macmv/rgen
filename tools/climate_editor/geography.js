"use strict";

const geographyTypes = ["standard", "hills", "mountain", "river", "canyon", "beach", "delta"];
const geographyTitle = id => id[0].toUpperCase() + id.slice(1);

function regionBiomeNames(region) {
  return [...new Set([...(region?.biomes || []).map(refName), ...Object.values(region?.geography_biomes || {})])];
}

function renderGeographicBiomes(mix, climate) {
  const panel = node("section");
  panel.className = "geo-panel";
  const header = node("div"), icons = node("div");
  header.className = "geo-header";
  icons.className = "geo-grid";
  for (const id of geographyTypes) {
    const icon = node("img");
    icon.src = "../../art/icons/geography/" + id + ".png";
    icon.alt = icon.title = geographyTitle(id);
    icons.append(icon);
  }
  header.append(node("h3", "Geographic biomes"), icons);
  panel.append(header);
  mix.append(panel);
  const names = new Set([...climate.ecoregions, ...(climate.also_eligible || [])].map(refName));
  for (const name of names) {
    const region = regions.get(name);
    if (!region) continue;
    const row = node("div"), grid = node("div");
    row.className = "geo-row";
    grid.className = "geo-grid";
    row.append(node("span", name), grid);
    panel.append(row);
    const assignments = region.geography_biomes || {};
    for (let start = 0; start < geographyTypes.length;) {
      const biome = assignments[geographyTypes[start]];
      let end = start + 1;
      while (end < geographyTypes.length && assignments[geographyTypes[end]] === biome) end++;
      const group = geographyTypes.slice(start, end);
      const bar = node("button", biome || "Assign biome…");
      bar.className = "geo-bar";
      bar.style.gridColumn = (start + 1) + " / span " + group.length;
      bar.dataset.region = name;
      bar.dataset.geographies = group.join(" ");
      if (biome) {
        let hash = 0;
        for (const ch of biome) hash = (Math.imul(31, hash) + ch.charCodeAt(0)) >>> 0;
        bar.style.backgroundColor = "hsl(" + hash % 360 + " 42% 82%)";
      }
      bar.title = name + " · " + group.map(geographyTitle).join(", ") + " · " + (biome || "Unassigned");
      bar.setAttribute("aria-label", bar.title);
      bar.onclick = () => editGeographies(region, group, bar);
      grid.append(bar);
      start = end;
    }
  }
}

function editGeographies(region, group, opener) {
  const dialog = el("geo-dialog"), choices = el("geo-targets"), input = el("geo-biome");
  el("geo-title").textContent = region.name;
  choices.replaceChildren();
  for (const id of geographyTypes) {
    const label = node("label"), checkbox = node("input");
    checkbox.type = "checkbox";
    checkbox.value = id;
    checkbox.checked = group.includes(id);
    label.append(checkbox, geographyTitle(id));
    choices.append(label);
  }
  const options = new Set([...generatorBiomeNames, ...[...regions.values()].flatMap(regionBiomeNames)]);
  el("geo-options").replaceChildren(...[...options].sort().map(name => new Option(name)));
  input.value = region.geography_biomes?.[group[0]] || "";
  const selected = () => [...choices.querySelectorAll(":checked")].map(input => input.value);
  function validate() {
    el("geo-apply").disabled = !selected().length || !input.value.trim();
    el("geo-clear").disabled = !selected().some(id => region.geography_biomes?.[id]);
  }
  function assign(name) {
    const map = {...region.geography_biomes};
    for (const id of selected()) {
      if (name) map[id] = name;
      else delete map[id];
    }
    if (Object.keys(map).length) region.geography_biomes = map;
    else delete region.geography_biomes;
    dialog.close();
    updateReviewButton();
    renderHierarchy();
    const bars = document.querySelectorAll(".geo-bar");
    const target = [...bars].find(bar => bar.dataset.region === region.name &&
      bar.dataset.geographies.split(" ").includes(group[0]));
    target?.focus({preventScroll:true});
  }
  input.oninput = choices.onchange = validate;
  el("geo-form").onsubmit = event => { event.preventDefault(); if (!el("geo-apply").disabled) assign(input.value.trim()); };
  el("geo-clear").onclick = () => assign("");
  el("geo-cancel").onclick = () => {dialog.close(); opener.focus();};
  validate();
  dialog.showModal();
  input.focus();
}

// Biome references from the Rust composition table, also available in offline file mode.
const generatorBiomeNames = (
  "arid_woodland arid_woodland_river bamboo_forest birch_aspen birch_woodland birch_woodland_beach " +
  "birch_woodland_river blank bog bogland bogland_river boreal_forest " +
  "boreal_forest_hills cedar_swamp chaparral_flats chaparral_flats_canyon chaparral_flats_hills chaparral_flats_mountains " +
  "chaparral_flats_river charred_woodland cherry_blossom_grove cherry_blossom_grove_mountains cherry_blossom_grove_river cloud_forest " +
  "coastal_dunes conifer_woodland conifer_woodland_hills conifer_woodland_mountains conifer_woodland_river craglands " +
  "cypress_swamp dark_oak_forest deep_jungle_mushroom_island deep_jungle_ocean desert_mountain desert_mountain_hills " +
  "desert_mountain_hills_salt desert_mountain_salt desert_mountain_scrub driftwood_coast elephant_grassland fern_gully " +
  "flooded_rainforest flooded_savanna floodplain fungal_growth gallery_woodland geo_test_beach " +
  "geo_test_canyon geo_test_delta geo_test_hills geo_test_mountains geo_test_mushroom_island geo_test_ocean " +
  "geo_test_river geo_test_standard glacier_error grassy_highlands gravel_strand jungle_thicket " +
  "lavender_beach lebanon_cedar_woodland lebanon_cedar_woodland_beach lebanon_cedar_woodland_canyon lebanon_cedar_woodland_hills lebanon_cedar_woodland_mountains " +
  "lebanon_cedar_woodland_river lush_desert_beach lush_desert_canyon lush_desert_delta lush_desert_river mangrove_swamp " +
  "mixed_bamboo_woodland mixed_bamboo_woodland_river monsoon_coast monsoon_forest monsoon_forest_hills monsoon_forest_river " +
  "monsoon_parkland montane_forest montane_mountain mossy_woodland mountain_oak muskeg " +
  "northern_birch_woodland northern_birch_woodland_river northern_highlands northern_shore open_boreal_woodland open_conifer_woodland " +
  "open_dune open_dune_beach open_dune_canyon open_dune_delta open_dune_river open_plains_canyon " +
  "open_plains_hills open_plains_mountains open_plains_river open_plains_standard open_savanna painted_mesa " +
  "painted_mesa_beach painted_mesa_delta painted_mesa_river prairie rainforest red_reed_marsh " +
  "red_rock_shore red_scrubland red_scrubland_river reed_marsh riparian_savanna_woodland riparian_woodland " +
  "river_jungle rocky_highlands rocky_scrubland rocky_shore rocky_steppe salt_flats_beach " +
  "salt_flats_canyon salt_flats_delta salt_flats_river salt_flats_standard salt_marsh savanna_dunes " +
  "savanna_scrub seasonal_woodland shrub_steppe subalpine_forest swamp tropical_beach " +
  "tundra wet_cedar_mountain wet_cedar_woodland wind_swept_beach wooded_savanna woodland " +
  "woodland_beach woodland_river"
).split(" ");
