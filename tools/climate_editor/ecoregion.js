"use strict";

function renderRegionPage(body, name) {
  const region = regions.get(name);
  if (!region) {
    body.append(node("p", "This ecoregion has no definition in the file."));
    return;
  }
  const page = node("div"), details = node("section"), rules = node("section");
  page.className = "region-page";
  page.append(details, rules);
  body.append(page);
  const breakdown = node("section");
  breakdown.className = "region-geographies";
  const assignments = node("div");
  assignments.className = "geography-assignments";
  breakdown.append(node("h3", "Geographic biomes"), assignments);
  for (const geo of geographyTypes) {
    const row = node("div");
    const icon = node("img");
    icon.src = "../../art/icons/geography/" + geo + ".png";
    icon.alt = "";
    const id = region.geography_biomes?.[geo];
    const button = node("button", id || "Assign biome…");
    button.className = "geo-bar";
    button.dataset.region = name;
    button.dataset.geographies = geo;
    button.setAttribute("aria-label", geographyTitle(geo) + " · " + (id || "Unassigned"));
    button.onclick = () => editGeographies(region, [geo], button);
    row.append(icon, node("span", geographyTitle(geo)), button);
    assignments.append(row);
  }
  details.append(breakdown);

  details.append(node("h3", "Used in climates"));
  const climatesList = node("div");
  climatesList.className = "region-climates";
  for (const climate of climates) {
    const member = climate.ecoregions.find(ref => refName(ref) === name);
    if (!member && !climate.also_eligible?.some(ref => refName(ref) === name)) continue;
    const share = !member ? "Also eligible" : member.percentage == null ? "" : member.percentage + "%";
    const button = node("button", [climate.name, share].filter(Boolean).join(" · "));
    button.onclick = () => chooseClimate(climate);
    climatesList.append(button);
  }
  details.append(climatesList);
  const pockets = region.pockets || [];
  const total = pockets.reduce((sum, p) => sum + p.chance, 0);
  const head = node("div"), add = node("button", "+ Add pocket");
  head.className = "section-head";
  add.disabled = pockets.length >= 7;
  add.onclick = () => editPocket(region);
  head.append(node("h3", "Pocket rules"), add);
  rules.append(head);
  for (const [index, pocket] of pockets.entries()) {
    const row = node("div"), edit = node("button", pocket.target), remove = node("button", "🗑");
    row.className = "pocket-row";
    edit.title = "Edit " + pocket.target;
    edit.onclick = () => editPocket(region, index);
    remove.setAttribute("aria-label", "Remove " + pocket.target + " pocket");
    remove.onclick = () => {
      region.pockets.splice(index, 1);
      if (!region.pockets.length) delete region.pockets;
      changed();
    };
    const geography = pocket.geographies?.map(geographyTitle).join(", ") || "All geographies";
    row.append(edit, node("small", [geographyTitle(pocket.type), pocket.chance + "%", pocket.diameter + " blocks", geography].join(" · ")), remove);
    rules.append(row);
  }
  rules.append(node("small", pockets.length + "/7 pockets · " + (100 - total) + "% ordinary " + name));
}

function editPocket(region, index) {
  const pockets = region.pockets || [];
  const current = pockets[index];
  const dialog = el("pocket-dialog"), type = el("pocket-type"), target = el("pocket-target");
  const chance = el("pocket-chance"), diameter = el("pocket-diameter");
  const remaining = 100 - pockets.reduce((sum, p, i) => sum + (i === index ? 0 : p.chance), 0);
  el("pocket-title").textContent = (current ? "Edit pocket" : "Add pocket") + " | " + region.name;
  type.value = current?.type || "ecoregion";
  function updateTargets() {
    const targets = type.value === "ecoregion"
      ? [...regions.keys()].filter(name => name !== region.name)
      : [...new Set([...regions.values()].flatMap(r => (r.pockets || []).filter(p => p.type === "vegetation").map(p => p.target)))];
    el("pocket-targets").replaceChildren(...targets.sort().map(name => new Option(name)));
    target.placeholder = type.value === "ecoregion" ? "Choose an ecoregion" : "Vegetation name";
    target.setCustomValidity("");
  }
  updateTargets();
  type.onchange = () => { target.value = ""; updateTargets(); };
  target.oninput = () => target.setCustomValidity("");
  target.value = current?.target || "";
  chance.max = remaining;
  chance.value = current?.chance ?? "";
  diameter.value = current?.diameter ?? "";
  const geos = el("pocket-geographies");
  geos.replaceChildren();
  for (const id of geographyTypes) {
    const label = node("label"), check = node("input");
    check.type = "checkbox";
    check.value = id;
    check.checked = current?.geographies?.includes(id) ?? true;
    label.append(check, geographyTitle(id));
    geos.append(label);
  }
  const checkboxes = [...geos.querySelectorAll("input")];
  geos.onchange = () => checkboxes[0].setCustomValidity("");
  el("pocket-form").onsubmit = event => {
    event.preventDefault();
    const name = target.value.trim();
    if (!name || (type.value === "ecoregion" && (!regions.has(name) || name === region.name))) {
      target.setCustomValidity(type.value === "ecoregion" ? "Choose another existing ecoregion." : "Enter a vegetation name.");
      target.reportValidity();
      return;
    }
    const selected = checkboxes.filter(c => c.checked).map(c => c.value);
    if (!selected.length) {
      checkboxes[0].setCustomValidity("Choose at least one geography.");
      checkboxes[0].reportValidity();
      return;
    }
    const rule = {...current, type: type.value, target: name, chance: chance.valueAsNumber, diameter: diameter.valueAsNumber};
    if (selected.length === geographyTypes.length) delete rule.geographies;
    else rule.geographies = selected;
    (region.pockets ||= [])[index ?? pockets.length] = rule;
    dialog.close();
    changed();
  };
  dialog.showModal();
  target.focus();
}

el("pocket-cancel").onclick = () => el("pocket-dialog").close();
el("add-region").onclick = () => {
  el("region-name").value = "";
  el("region-name").setCustomValidity("");
  el("region-membership").textContent = "Add as also eligible in " + selectedClimate.name + ".";
  el("region-dialog").showModal();
  el("region-name").focus();
};
el("region-name").oninput = event => event.target.setCustomValidity("");
el("region-cancel").onclick = () => el("region-dialog").close();
el("region-form").onsubmit = event => {
  event.preventDefault();
  const field = el("region-name"), name = field.value.trim();
  if (!name || [...regions.keys()].some(existing => existing.toLowerCase() === name.toLowerCase())) {
    field.setCustomValidity(name ? "This ecoregion already exists." : "Enter an ecoregion name.");
    field.reportValidity();
    return;
  }
  const region = {name};
  regions.set(name, region);
  climateDocument.find(s => s.type === "ecoregions").ecoregions.push(region);
  if (![...selectedClimate.ecoregions, ...(selectedClimate.also_eligible || [])].some(ref => refName(ref) === name)) {
    (selectedClimate.also_eligible ||= []).push(name);
  }
  selectedRegion = name;
  el("region-dialog").close();
  changed();
};
