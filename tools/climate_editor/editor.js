"use strict";
const el = id => document.getElementById(id);
const palette = ["#dceefa","#9fcfe7","#bab1da","#dbc5a6","#ead080","#a5d7c2","#c1dc96","#70b6aa","#edb5a2","#f2a353","#94c5d8","#dbdf82","#9bc780","#58b48b"];
let table, climates, regions, selectedFamily, selectedClimate, selectedRegion, selectedBiome;

let climateDocument, familyMembers, viewingUnassigned;

function node(tag, text) {
  const result = document.createElement(tag);
  if (text != null) result.textContent = text;
  return result;
}
function color(climate) {
  return climate.color || palette[climates.indexOf(climate) % palette.length];
}
function paint(element, climate) {
  element.style.backgroundColor = color(climate);
  const rgb = getComputedStyle(element).backgroundColor.match(/[\d.]+/g);
  if (rgb) element.style.color = (+rgb[0]*0.299 + +rgb[1]*0.587 + +rgb[2]*0.114 < 132) ? "white" : "#14271e";
}
let originalDocument, projectRevision;

let bookmarkStore, bookmarks;

function load(data) {
  const original = structuredClone(data);
  const t = data.find(s => s.type === "climate_table");
  const cs = data.find(s => s.type === "climates")?.climates;
  const rs = data.find(s => s.type === "ecoregions")?.ecoregions;
  if (!Array.isArray(cs) || !Array.isArray(rs) || !t?.raw_climate_table?.length ||
      !t.raw_climate_table.every(row => Array.isArray(row) && row.length === t.raw_climate_table[0].length) ||
      !cs.every(c => typeof c.name === "string" && typeof c.key === "string" && Array.isArray(c.ecoregions)) ||
      !Number.isFinite(t.default_curve_value)) throw Error("Invalid climate data");
  const climateSection = data.find(s => s.type === "climates");
  let familySection = data.find(s => s.type === "families" || (!s.type && s.families));
  const members = new Map();
  if (familySection && !(Object.keys(familySection.families ?? {}).length === 0 && cs.some(c => "family" in c))) {
    const groups = familySection.families;
    if (!groups || typeof groups !== "object" || Array.isArray(groups)) throw Error("Invalid families");
    const available = new Set(cs.map(c => c.key));
    for (const [name, keys] of Object.entries(groups)) {
      if (!name.trim() || !Array.isArray(keys) || !keys.every(key => available.delete(key))) {
        throw Error("Invalid family membership");
      }
      members.set(name, new Set(keys));
    }
  } else {
    // Older files stored the membership on each climate and empty families in a list.
    for (const name of climateSection.families ?? []) members.set(name, new Set());
    for (const c of cs) {
      if (c.family === null) continue;
      const name = c.family || c.name;
      if (!members.has(name)) members.set(name, new Set());
      members.get(name).add(c.key);
    }
  }
  if (!familySection) {
    familySection = {};
    data.splice(data.indexOf(climateSection), 0, familySection);
  }
  familySection.type = "families";
  familySection.families = Object.fromEntries([...members].map(([name, keys]) => [name, [...keys]]));
  delete climateSection.families;
  for (const c of cs) delete c.family;
  rs.forEach(migrateBiomeRefs);
  const storageKey = "rgen.bookmarks:" + location.pathname + ":";
  if (bookmarkStore !== storageKey) {
    bookmarkStore = storageKey;
    bookmarks = readBookmarks();
    // Older project bookmarks stored the letter before Polar Tundra moved from O to B.
    if (cs.some(c => c.key === "B" && c.name === "Polar Tundra")) {
      let migrated = false;
      for (const mark of bookmarks) {
        if (!mark.climate || mark.climateKeyVersion === 2) continue;
        if (mark.climate === "O") mark.climate = "B";
        else if (/^[B-N]$/.test(mark.climate)) mark.climate = String.fromCharCode(mark.climate.charCodeAt(0) + 1);
        mark.climateKeyVersion = 2;
        migrated = true;
      }
      if (migrated) saveBookmarks();
    }
    for (const mark of bookmarks) if (mark.biome) mark.biome = qualifiedBiome(mark.biome);
  }
  climateDocument = data;
  familyMembers = members;
  viewingUnassigned = false;
  originalDocument = original;
  el("saved-status").textContent = "";
  el("compare").disabled = !differences(originalDocument, climateDocument).length;
  table = t; climates = cs; regions = new Map(rs.map(r => [r.name, r]));
  selectedFamily = selectedClimate = selectedRegion = selectedBiome = null;
  el("k").value = t.magnus_curve_value === "" ? t.default_curve_value : t.magnus_curve_value ?? t.default_curve_value;
  el("k").dataset.custom = el("k").value;
  el("default").checked = t.magnus_curve_value == null || t.magnus_curve_value === "" || t.magnus_curve_value === t.default_curve_value;
  el("default-value").textContent = '(' + t.default_curve_value + ')';
  el("enabled").checked = true;
  el("formula").textContent = "humidity ≤ round(2 + 13 × (temperature / 15)ᵏ)";
  el("formula").title = t.magnus_formula;
  el("error").hidden = true;
  renderGrid(); renderHierarchy();
}
function renderGrid() {
  const grid = el("grid"), rows = table.raw_climate_table, width = rows[0].length;
  const useDefault = el("default").checked, enabled = el("enabled").checked;
  el("k").disabled = useDefault || !enabled;
  el("default").disabled = !enabled;
  const k = useDefault ? table.default_curve_value : el("k").valueAsNumber;
  if (!Number.isFinite(k) || k <= 0) return;
  grid.replaceChildren();
  el("size").textContent = width + " × " + rows.length;
  const title = grid.insertRow();
  const axis = node("th", table.columns); axis.colSpan = width; axis.className = "axis";
  const corner = node("th"); corner.colSpan = 2; title.append(corner, axis);
  const labels = grid.insertRow();
  const y = node("th", table.rows); y.rowSpan = rows.length + 1; y.className = "axis vertical";
  labels.append(y, node("th"));
  for (let x = 0; x < width; x++) labels.append(node("th", x));
  const keys = new Map(climates.map(c => [c.key,c]));
  rows.forEach((row, h) => {
    const tr = grid.insertRow();
    tr.append(node("th", h));
    row.forEach((key, t) => {
      const cell = tr.insertCell();
      cell.dataset.row = h;
      cell.dataset.column = t;
      cell.tabIndex = h === 0 && t === 0 ? 0 : -1;
      const masked = enabled && h > Math.round(2 + 13 * (t / 15) ** k);
      const climate = keys.get(key);
      if (masked || !climate) {
        cell.className = masked ? "masked" : "blank";
        cell.title = masked ? "Outside Magnus curve" : "Unassigned";
      } else {
        cell.textContent = key; cell.title = climate.name; cell.dataset.key = key;
        paint(cell, climate);
      }
      cell.title += " · Double-click to assign climate";
    });
  });
}
function chooseClimate(c) {
  selectedClimate = c; selectedFamily = familyOf(c); viewingUnassigned = !selectedFamily;
  selectedRegion = selectedBiome = null; renderHierarchy();
}
function chooseRegion(name) {
  selectedRegion = name;
  selectedBiome = null;
  renderHierarchy();
}

function readBookmarks() {
  try {
    const saved = JSON.parse(localStorage.getItem(bookmarkStore) || "[]");
    return Array.isArray(saved) ? saved.filter(p => p && typeof p === "object") : [];
  } catch { return []; }
}

function saveBookmarks() {
  try { localStorage.setItem(bookmarkStore, JSON.stringify(bookmarks)); }
  catch { /* Bookmarks remain available for this session when storage is disabled. */ }
}

function renderBookmarks() {
  const page = selectedClimate ? {climate: selectedClimate.key, climateKeyVersion: 2, region: selectedRegion, biome: selectedBiome} :
    selectedFamily ? {family: selectedFamily} : null;
  const matches = mark => page && mark.family === page.family && mark.climate === page.climate &&
    mark.region === page.region && mark.biome === page.biome;
  const index = bookmarks.findIndex(matches);
  const toggle = el("bookmark-page");
  toggle.hidden = !page;
  toggle.setAttribute("aria-pressed", String(index >= 0));
  toggle.title = index >= 0 ? "Remove bookmark" : "Bookmark this page";
  toggle.setAttribute("aria-label", toggle.title);
  toggle.onclick = () => {
    if (index >= 0) bookmarks.splice(index, 1);
    else bookmarks.push(page);
    saveBookmarks();
    renderBookmarks();
  };

  const list = el("bookmarks");
  list.replaceChildren();
  for (const mark of bookmarks) {
    const climate = climates.find(c => c.key === mark.climate);
    if (mark.family ? !familyMembers.has(mark.family) : !climate) continue;
    if (mark.region && !regions.has(mark.region) && ![...climate.ecoregions, ...(climate.also_eligible || [])].some(r => refName(r) === mark.region)) continue;
    if (mark.biome && !allBiomeIds().includes(mark.biome)) continue;
    const path = [mark.family || climate.name, mark.region, mark.biome].filter(Boolean);
    const button = node("button", mark.biome ? biomeLabel(mark.biome) : path[path.length - 1]);
    button.title = path.join(" / ");
    button.setAttribute("aria-label", button.title);
    if (matches(mark)) button.setAttribute("aria-current", "page");
    button.onclick = () => {
      if (mark.family) {
        el("families").checked = true;
        editFamily(mark.family);
      } else {
        selectedClimate = climate;
        selectedFamily = familyOf(climate);
        viewingUnassigned = !selectedFamily;
        if ((mark.region && ![...climate.ecoregions, ...(climate.also_eligible || [])].some(r => refName(r) === mark.region)) ||
            (mark.biome && !regionBiomeNames(regions.get(mark.region)).includes(mark.biome))) el("categorized").checked = false;
        selectedRegion = mark.region;
        selectedBiome = mark.biome;
        renderHierarchy();
      }
      toggle.focus({preventScroll: true});
    };
    list.append(button);
  }
}

function renderHierarchy() {
  const families = el("families").checked;
  const categorized = el("categorized").checked;
  const path = el("path"), entries = el("entries");
  path.replaceChildren(); entries.replaceChildren();
  function crumb(name, back) {
    if (path.childElementCount) path.append(node("span","/"));
    const button = node("button",name);
    button.onclick = () => { back(); renderHierarchy(); };
    path.append(button);
  }
  crumb(families ? "Families" : "Climates", () => { viewingUnassigned = false; selectedFamily = selectedClimate = selectedRegion = selectedBiome = null; });
  if (families && (selectedFamily || viewingUnassigned)) crumb(selectedFamily || "Unassigned climates", () => { selectedClimate = selectedRegion = selectedBiome = null; });
  if (selectedClimate) crumb(selectedClimate.name, () => { selectedRegion = selectedBiome = null; });
  if (selectedRegion) crumb(selectedRegion, () => { selectedBiome = null; });
  if (selectedBiome) path.append(node("span","/"), node("strong",biomeLabel(selectedBiome)));
  function entry(name, detail, open, climate) {
    const button = node("button"); button.className = "entry"; entries.append(button);
    if (climate) {
      const key = node("b",climate.key); button.append(key); paint(key,climate);
    }
    button.append(node("span",name), node("small",detail));
    button.onclick = open;
    return button;
  }
  let level;
  if (selectedBiome) { level = biomeLabel(selectedBiome); }
  else if (selectedRegion) {
    level = "Biomes";
    for (const name of categorized ? regionBiomeNames(regions.get(selectedRegion)) : allBiomeIds()) {
      entry(biomeLabel(name), name, () => { selectedBiome = name; renderHierarchy(); }).title = name;
    }
    if (!entries.childElementCount) {
      const p = node("p","No biome references defined."); p.className = "empty"; entries.append(p);
    }
  } else if (selectedClimate) {
    level = "Ecoregions";
    const choices = new Map();
    for (const region of selectedClimate.ecoregions) {
      if (typeof region === "string") choices.set(region, "");
      else choices.set(region.name, region.percentage + "%");
    }
    for (const name of selectedClimate.also_eligible || []) {
      if (!choices.has(name)) choices.set(name, "Also eligible");
    }
    if (!categorized) for (const name of regions.keys()) if (!choices.has(name)) choices.set(name, "");
    for (const [name, detail] of choices) {
      entry(name, detail, () => chooseRegion(name)).dataset.region = name;
    }
  } else if (!families || selectedFamily || viewingUnassigned) {
    level = "Climates";
    for (const c of climates.filter(c => !categorized || !families || familyOf(c) === selectedFamily)) {
      entry(c.name, "", () => chooseClimate(c), c);
    }
  } else {
    level = "Families";
    for (const family of familyMembers.keys()) {
      const count = climates.filter(c => familyOf(c) === family).length;
      entry(family, count + (count === 1 ? " climate" : " climates"),
        () => editFamily(family));
    }
    if (climates.some(c => familyOf(c) === null)) {
      entry("Unassigned climates", "", () => { viewingUnassigned = true; renderHierarchy(); });
    }
  }
  const add = el("hierarchy-add");
  const actions = {
    Families: ["Add Family", openFamilyDialog],
    Climates: ["Add Climate", openClimateDialog],
    Ecoregions: ["Add Ecoregion", openRegionDialog],
    Biomes: ["Add Biome", () => editGeographies(regions.get(selectedRegion), [], add)]
  };
  add.hidden = !!selectedBiome;
  if (!selectedBiome) {
    [add.textContent, add.onclick] = actions[level];
    add.disabled = level === "Biomes" && !regions.has(selectedRegion);
  }
  renderEditPanel(families);
  renderBookmarks();
  el("level").textContent = level;
  el("count").textContent = selectedBiome ? "" : String(entries.querySelectorAll("button").length);
}
function familyOf(climate) {
  for (const [name, keys] of familyMembers) {
    if (keys.has(climate.key)) return name;
  }
  return null;
}

function assignFamily(climate, name) {
  const previous = familyOf(climate);
  if (previous !== null) familyMembers.get(previous).delete(climate.key);
  if (name !== null) familyMembers.get(name).add(climate.key);
}

function editFamily(family) {
  selectedFamily = family;
  selectedClimate = selectedRegion = selectedBiome = null;
  viewingUnassigned = false;
  renderHierarchy();
}

function renderEditPanel(showFamilies) {
  const body = el("edit-body");
  body.querySelector(".mix-slider")?.noUiSlider?.destroy();
  body.replaceChildren();
  const isFamily = showFamilies && !selectedClimate && !viewingUnassigned;
  const type = selectedBiome ? "Biome" : selectedRegion ? "Ecoregion" : selectedClimate ? "Climate" : "Family";
  const name = selectedBiome || selectedRegion || selectedClimate?.name || selectedFamily;
  el("edit-title").textContent = name ? "Edit " + type + " | " + (selectedBiome ? biomeLabel(name) : name) : "Edit panel";
  el("edit-title").title = selectedBiome || "";
  const pencil = el("rename-item");
  pencil.hidden = !name;
  pencil.title = "Rename " + type.toLowerCase();
  pencil.setAttribute("aria-label", pencil.title);
  pencil.onclick = () => renameItem(type, name);
  if (selectedRegion && !selectedBiome) renderRegionPage(body, selectedRegion);
  if (selectedClimate && !selectedRegion) renderClimateMix(body, selectedClimate);
  if (!isFamily || !selectedFamily) return;

  const outsiders = climates.filter(c => familyOf(c) !== selectedFamily);
  function climatePicker(current) {
    const select = node("select");
    select.setAttribute("aria-label", current ? "Swap " + current.name : "Climate to add");
    if (!current) {
      const placeholder = new Option("Choose a climate…", "");
      placeholder.disabled = true;
      select.add(placeholder);
    }
    for (const c of current ? [current, ...outsiders] : outsiders) {
      const family = familyOf(c);
      const suffix = c === current ? "" : " (" + (family || "Unassigned") + ")";
      select.add(new Option(c.name + suffix, c.key));
    }
    select.value = current?.key ?? "";
    return select;
  }

  for (const c of climates.filter(c => familyOf(c) === selectedFamily)) {
    const row = node("div");
    row.className = "member-row";
    const key = node("b", c.key);
    row.append(key);
    const select = climatePicker(c);
    select.onchange = () => {
      const replacement = climates.find(other => other.key === select.value);
      assignFamily(c, familyOf(replacement));
      assignFamily(replacement, selectedFamily);
      changed();
    };
    const remove = node("button", "🗑");
    remove.className = "remove-member";
    remove.title = "Remove " + c.name + " from " + selectedFamily;
    remove.setAttribute("aria-label", remove.title);
    remove.onclick = () => { assignFamily(c, null); changed(); };
    row.append(select, remove);
    body.append(row);
    paint(key, c);
  }
  const add = node("button", "Assign existing climate");
  add.className = "add-member";
  add.disabled = outsiders.length === 0;
  add.onclick = () => {
    const select = climatePicker(null);
    select.onchange = () => {
      assignFamily(climates.find(c => c.key === select.value), selectedFamily);
      changed();
    };
    body.replaceChild(select, add);
    select.focus();
  };
  body.append(add);
}

function refName(ref) { return typeof ref === "string" ? ref : ref.name; }

function renameRefs(refs, before, after) {
  refs?.forEach((ref, index) => {
    if (refName(ref) !== before) return;
    if (typeof ref === "string") refs[index] = after;
    else ref.name = after;
  });
}

function renameItem(type, before) {
  const field = el("rename-name");
  field.value = before;
  field.setCustomValidity("");
  el("rename-title").textContent = "Rename " + type;
  el("rename-form").onsubmit = event => {
    event.preventDefault();
    const after = type === "Biome" ? qualifiedBiome(field.value.trim()) : field.value.trim();
    let names;
    switch (type) {
      case "Family": names = [...familyMembers.keys()]; break;
      case "Climate": names = climates.map(c => c.name); break;
      case "Ecoregion": names = [...regions.keys(), ...climates.flatMap(c =>
        [...c.ecoregions, ...(c.also_eligible || [])].map(refName))]; break;
      case "Biome": names = [...regions.values()].flatMap(regionBiomeNames); break;
    }
    if (!after || names.some(n => n !== before && n.toLowerCase() === after.toLowerCase())) {
      field.setCustomValidity(after ? "That name is already in use." : "Enter a name.");
      field.reportValidity();
      return;
    }
    el("rename-dialog").close();
    if (before === after) return;
    switch (type) {
      case "Family":
        familyMembers = new Map([...familyMembers].map(([name, keys]) =>
          [name === before ? after : name, keys]));
        selectedFamily = after;
        break;
      case "Climate":
        selectedClimate.name = after;
        renderGrid();
        break;
      case "Ecoregion": {
        const region = regions.get(before);
        if (region) {
          region.name = after;
          regions.delete(before);
          regions.set(after, region);
        }
        for (const c of climates) {
          renameRefs(c.ecoregions, before, after);
          renameRefs(c.also_eligible, before, after);
        }
        for (const host of regions.values()) {
          for (const pocket of host.pockets || []) {
            if (pocket.type === "ecoregion" && pocket.target === before) pocket.target = after;
          }
        }
        selectedRegion = after;
        break;
      }
      case "Biome":
        for (const region of regions.values()) {
          renameRefs(region.biomes, before, after);
          for (const [geo, biome] of Object.entries(region.geography_biomes || {})) {
            if (biome === before) region.geography_biomes[geo] = after;
          }
        }
        selectedBiome = after;
        break;
    }
    const bookmarkField = {Family: "family", Ecoregion: "region", Biome: "biome"}[type];
    if (bookmarkField) {
      for (const mark of bookmarks) if (mark[bookmarkField] === before) mark[bookmarkField] = after;
      saveBookmarks();
    }
    changed();
    el("rename-item").focus();
  };
  el("rename-dialog").showModal();
  field.select();
}
el("cancel-rename").onclick = () => el("rename-dialog").close();
el("rename-name").oninput = event => event.target.setCustomValidity("");

function changed() {
  // Keep empty families when saving and reopening the document.
  climateDocument.find(s => s.type === "families").families =
    Object.fromEntries([...familyMembers].map(([name, keys]) => [name, [...keys]]));
  updateReviewButton();
  renderHierarchy();
}

function openFamilyDialog() {
  el("family-name").value = "";
  el("family-name").setCustomValidity("");
  el("new-family").showModal();
  el("family-name").focus();
}
el("cancel-family").onclick = () => el("new-family").close();
el("family-name").oninput = event => event.target.setCustomValidity("");
el("family-form").onsubmit = event => {
  event.preventDefault();
  const field = el("family-name"), name = field.value.trim();
  if (!name || [...familyMembers.keys()].some(f => f.toLowerCase() === name.toLowerCase())) {
    field.setCustomValidity(name ? "This family already exists." : "Enter a family name.");
    field.reportValidity();
    return;
  }
  familyMembers.set(name, new Set());
  el("new-family").close();
  editFamily(name);
  changed();
};
function openClimateDialog() {
  const form = el("climate-form");
  form.reset();
  const used = new Set(climates.map(c => c.key.toUpperCase()));
  let index = 0;
  function keyAt(i) {
    return i < 26 ? String.fromCharCode(65 + i) : keyAt(Math.floor(i / 26) - 1) + keyAt(i % 26);
  }
  while (used.has(keyAt(index)) || keyAt(index) === "X") index++;
  el("climate-key").value = keyAt(index);
  for (const id of ["climate-name", "climate-key"]) el(id).setCustomValidity("");
  const choices = [...regions.values()].filter(r => r.geography_biomes?.standard);
  el("climate-initial").replaceChildren(new Option("Choose an ecoregion…", ""),
    ...choices.map(r => new Option(r.name, r.name)));
  el("new-climate").showModal();
  el("climate-name").focus();
}
el("cancel-climate").onclick = () => el("new-climate").close();
el("climate-form").oninput = event => event.target.setCustomValidity("");
el("climate-form").onsubmit = event => {
  event.preventDefault();
  const nameField = el("climate-name"), keyField = el("climate-key");
  const name = nameField.value.trim(), key = keyField.value.trim().toUpperCase();
  if (!name || climates.some(c => c.name.toLowerCase() === name.toLowerCase()))
    nameField.setCustomValidity("Enter a unique climate name.");
  if (!key || key === "X" || climates.some(c => c.key.toUpperCase() === key))
    keyField.setCustomValidity("Choose an unused key. X is reserved for masked cells.");
  if (!event.target.reportValidity()) return;
  const climate = {name, key, color: null, ecoregions: [{name: el("climate-initial").value, percentage: 100}], also_eligible: []};
  climates.push(climate);
  if (el("families").checked && selectedFamily) assignFamily(climate, selectedFamily);
  el("new-climate").close();
  chooseClimate(climate);
  renderGrid();
  changed();
};
function isRecord(value) {
  return value !== null && typeof value === "object" && !Array.isArray(value);
}

// Report arrays of keys as a unit so membership edits are easy to read.
function differences(before, after, path = "$", result = []) {
  if (before === after) return result;
  if (isRecord(before) && isRecord(after)) {
    for (const key of new Set([...Object.keys(before), ...Object.keys(after)])) {
      const child = path + "[" + JSON.stringify(key) + "]";
      differences(Object.hasOwn(before, key) ? before[key] : undefined,
        Object.hasOwn(after, key) ? after[key] : undefined, child, result);
    }
  } else if (Array.isArray(before) && Array.isArray(after) && before.length === after.length &&
      after.some(item => item !== null && typeof item === "object")) {
    after.forEach((item, i) => differences(before[i], item, path + "[" + i + "]", result));
  } else if (JSON.stringify(before) !== JSON.stringify(after)) {
    result.push({path, before, after});
  }
  return result;
}

// Keep table rows, key lists, and weighted ecoregion references on one line.
function formatJson(value, depth = 0) {
  const indent = "  ".repeat(depth), next = indent + "  ";
  if (Array.isArray(value)) {
    const items = value.map(item => formatJson(item, depth + 1));
    if (value.every(item => typeof item !== "object" || item === null || isRecord(item) && "percentage" in item)) {
      return "[" + items.join(", ") + "]";
    }
    return "[\n" + next + items.join(",\n" + next) + "\n" + indent + "]";
  }
  if (isRecord(value)) {
    const entries = Object.entries(value).map(([key, item]) => JSON.stringify(key) + ": " + formatJson(item, depth + 1));
    if (!entries.length || ("name" in value && entries.length === 1) || "percentage" in value) {
      return "{" + entries.join(", ") + "}";
    }
    return "{\n" + next + entries.join(",\n" + next) + "\n" + indent + "}";
  }
  return JSON.stringify(value);
}

function updateReviewButton() {
  el("saved-status").textContent = "";
  const frozen = climates.filter(climate => frozenMixes.has(climate));
  el("compare").disabled = frozen.length > 0 || !differences(originalDocument, climateDocument).length;
  el("compare").title = frozen.length ? "Unfreeze to compare: " + frozen.map(c => c.name).join(", ") : "";
}

let reviewed, submitting = false;
el("compare").onclick = () => {
  reviewed = structuredClone(climateDocument);
  const changes = differences(originalDocument, reviewed);
  const list = el("diff");
  list.replaceChildren();
  for (const change of changes) {
    const section = node("section");
    section.append(node("h3", change.path));
    if (change.before !== undefined) section.append(node("pre", "− " + formatJson(change.before)));
    if (change.after !== undefined) {
      const added = node("pre", "+ " + formatJson(change.after));
      added.className = "addition";
      section.append(added);
    }
    list.append(section);
  }
  el("review-message").textContent = changes.length ? "File: rgen/climates.json" : "No changes since opening the file.";
  el("submit-changes").disabled = changes.length === 0;
  el("review").showModal();
};
el("back").onclick = () => el("review").close();
el("review").oncancel = event => { if (submitting) event.preventDefault(); };
el("submit-changes").onclick = async () => {
  if (submitting) return;
  submitting = true;
  el("submit-changes").disabled = el("back").disabled = true;
  try {
    const response = await fetch("/project/climates.json", {
      method: "POST",
      headers: {"Content-Type": "application/json", "If-Match": projectRevision},
      body: formatJson(reviewed) + "\n"
    });
    if (!response.ok) throw Error(await response.text() || "Could not save to the project file.");
    projectRevision = response.headers.get("ETag");
    originalDocument = reviewed;
    el("compare").disabled = true;
    el("review").close();
    el("saved-status").textContent = "Saved to rgen/climates.json";
  } catch (error) {
    el("review-message").textContent = error.message;
  } finally {
    submitting = false;
    el("back").disabled = el("submit-changes").disabled = false;
  }
};

el("grid").onclick = event => {
  const key = event.target.dataset.key;
  if (key) chooseClimate(climates.find(c => c.key === key));
};
function openCellPicker(cell) {
  const h = Number(cell.dataset.row), t = Number(cell.dataset.column);
  const current = table.raw_climate_table[h][t];
  const dialog = el("cell-picker"), choices = el("cell-choices");
  el("cell-position").textContent = table.columns + " " + t + " · " + table.rows + " " + h +
    (cell.classList.contains("masked") ? " · Outside Magnus curve" : "");
  choices.replaceChildren();
  for (const climate of climates) {
    const button = node("button"), key = node("b", climate.key);
    button.append(key, node("span", climate.name));
    choices.append(button);
    paint(key, climate);
    if (climate.key === current) {
      button.setAttribute("aria-current", "true");
      button.append(node("small", "Current"));
    }
    button.onclick = () => {
      dialog.close();
      if (climate.key !== current) {
        table.raw_climate_table[h][t] = climate.key;
        renderGrid();
        updateReviewButton();
      }
      chooseClimate(climate);
      focusGridCell(h, t);
    };
  }
  dialog.showModal();
  (choices.querySelector("[aria-current]") || choices.firstElementChild || el("cancel-cell")).focus();
}

function focusGridCell(row, column) {
  const grid = el("grid");
  const cell = grid.querySelector('td[data-row="' + row + '"][data-column="' + column + '"]');
  if (!cell) return;
  grid.querySelector('td[tabindex="0"]').tabIndex = -1;
  cell.tabIndex = 0;
  cell.focus({preventScroll: true});
}

el("grid").ondblclick = event => {
  const cell = event.target.closest("td");
  if (cell) openCellPicker(cell);
};
el("grid").onkeydown = event => {
  const cell = event.target.closest("td");
  if (!cell) return;
  let row = Number(cell.dataset.row), column = Number(cell.dataset.column);
  switch (event.key) {
    case "Enter": case " ": openCellPicker(cell); break;
    case "ArrowLeft": focusGridCell(row, column - 1); break;
    case "ArrowRight": focusGridCell(row, column + 1); break;
    case "ArrowUp": focusGridCell(row - 1, column); break;
    case "ArrowDown": focusGridCell(row + 1, column); break;
    default: return;
  }
  event.preventDefault();
};
el("cancel-cell").onclick = () => el("cell-picker").close();
el("categorized").onchange = () => {
  if (el("categorized").checked && selectedBiome && !regionBiomeNames(regions.get(selectedRegion)).includes(selectedBiome)) selectedBiome = null;
  if (el("categorized").checked && selectedRegion && ![...selectedClimate.ecoregions, ...(selectedClimate.also_eligible || [])].some(ref => refName(ref) === selectedRegion)) selectedRegion = selectedBiome = null;
  renderHierarchy();
};
el("families").onchange = () => {
  selectedFamily = selectedClimate ? familyOf(selectedClimate) : null;
  viewingUnassigned = !!selectedClimate && !selectedFamily;
  renderHierarchy();
};
el("enabled").onchange = renderGrid;
el("default").onchange = () => {
  const field = el("k");
  if (el("default").checked) {
    field.dataset.custom = field.value;
    field.value = table.default_curve_value;
  } else {
    field.value = field.dataset.custom || table.default_curve_value;
    if (!(field.valueAsNumber > 0)) field.value = table.default_curve_value;
  }
  table.magnus_curve_value = el("default").checked ? null : field.valueAsNumber;
  updateReviewButton();
  renderGrid();
};
el("k").oninput = () => {
  const k = el("k").valueAsNumber;
  if (Number.isFinite(k) && k > 0) {
    table.magnus_curve_value = k;
    updateReviewButton();
    renderGrid();
  }
};
const main = document.querySelector("main"), handle = el("handle");
function resize(height, manual = true) {
  if (manual) main.classList.add("manually-sized");
  const max = Math.max(54, main.clientHeight - 52);
  const value = Math.round(Math.max(54, Math.min(max,height)));
  main.style.setProperty("--edit-height",value + "px");
  handle.setAttribute("aria-valuemin",54);
  handle.setAttribute("aria-valuemax",max);
  handle.setAttribute("aria-valuenow",value);
}
handle.onpointerdown = event => { handle.setPointerCapture(event.pointerId); event.preventDefault(); };
handle.onpointermove = event => {
  if (handle.hasPointerCapture(event.pointerId)) resize(el("edit").getBoundingClientRect().bottom - event.clientY + 6);
};
handle.onkeydown = event => {
  if (!["ArrowUp","ArrowDown","Home","End"].includes(event.key)) return;
  event.preventDefault();
  resize(event.key === "Home" ? 54 : event.key === "End" ? main.clientHeight :
    el("edit").offsetHeight + (event.key === "ArrowUp" ? 24 : -24));
};
window.onresize = () => resize(el("edit").offsetHeight, false);
