"use strict";

const geographyTypes = ["standard", "hills", "mountain", "river", "canyon", "beach", "delta"];
const geographyTitle = id => id[0].toUpperCase() + id.slice(1);

// Register aliases only for explicitly catalogued variants. Standalone names
// such as desert_mountain and arid_hills keep their original identities.
const biomeLabels = new Map();
const biomeAliases = new Map();
for (const [label, ids] of Object.entries(biomeNames)) {
  for (const id of ids) {
    biomeLabels.set(id, label);
    if (id.includes("(")) biomeAliases.set(id.replace("(", "_").slice(0, -1), id);
  }
}
function qualifiedBiome(id) { return biomeAliases.get(id) || id; }
function biomeLabel(id) { return biomeLabels.get(qualifiedBiome(id)) || id; }

function migrateBiomeRefs(region) {
  for (const [geo, id] of Object.entries(region.geography_biomes || {})) {
    region.geography_biomes[geo] = qualifiedBiome(id);
  }
  region.biomes?.forEach((ref, i) => {
    if (typeof ref === "string") region.biomes[i] = qualifiedBiome(ref);
    else ref.name = qualifiedBiome(ref.name);
  });
}

function regionBiomeNames(region) {
  return [...new Set([...(region?.biomes || []).map(refName), ...Object.values(region?.geography_biomes || {})])];
}

function allBiomeIds() {
  return [...new Set([...biomeLabels.keys(), ...[...regions.values()].flatMap(regionBiomeNames),
    ...climates.flatMap(c => Object.values(c.geography_biomes || {}).map(qualifiedBiome))])].sort();
}

function renderGeographicBiomes(mix, names) {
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
      const label = biomeLabel(biome);
      let end = start + 1;
      while (end < geographyTypes.length && biomeLabel(assignments[geographyTypes[end]]) === label) end++;
      const group = geographyTypes.slice(start, end);
      const bar = node("button", label || "Assign biome…");
      bar.className = "geo-bar";
      bar.style.gridColumn = (start + 1) + " / span " + group.length;
      bar.dataset.region = name;
      bar.dataset.geographies = group.join(" ");
      if (biome) {
        let hash = 0;
        for (const ch of label) hash = (Math.imul(31, hash) + ch.charCodeAt(0)) >>> 0;
        bar.style.backgroundColor = "hsl(" + hash % 360 + " 42% 82%)";
      }
      const ids = [...new Set(group.map(geo => assignments[geo]))];
      bar.title = name + " · " + group.map(geographyTitle).join(", ") + " · " + (biome ? ids.join(", ") : "Unassigned");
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
  const options = allBiomeIds();
  el("geo-options").replaceChildren(...[...options].sort().map(name => Object.assign(new Option(biomeLabel(name), name), {label: biomeLabel(name)})));
  const ids = new Set(group.map(geo => region.geography_biomes?.[geo]));
  input.value = ids.size === 1 ? region.geography_biomes?.[group[0]] || "" : "";
  input.placeholder = ids.size > 1 ? "Multiple variants · choose a replacement" : "Choose or enter a biome";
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
  el("geo-form").onsubmit = event => { event.preventDefault(); if (!el("geo-apply").disabled) assign(qualifiedBiome(input.value.trim())); };
  el("geo-clear").onclick = () => assign("");
  el("geo-cancel").onclick = () => {dialog.close(); opener.focus();};
  validate();
  dialog.showModal();
  input.focus();
}
