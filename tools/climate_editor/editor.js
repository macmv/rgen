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
let originalDocument, fileHandle, rememberedHandle, projectRevision;
const projectMode = location.pathname === "/project" && location.hostname === "127.0.0.1";

let bookmarkStore, bookmarks;

function load(data, handle = null) {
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
  const storageKey = "rgen.bookmarks:" + location.pathname + ":" + (handle?.name || "");
  if (bookmarkStore !== storageKey) {
    bookmarkStore = storageKey;
    bookmarks = readBookmarks();
    for (const mark of bookmarks) if (mark.biome) mark.biome = qualifiedBiome(mark.biome);
  }
  climateDocument = data;
  familyMembers = members;
  viewingUnassigned = false;
  originalDocument = original;
  fileHandle = handle;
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
  const page = selectedClimate ? {climate: selectedClimate.key, region: selectedRegion, biome: selectedBiome} :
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
    if (mark.region && ![...climate.ecoregions, ...(climate.also_eligible || [])].some(r => refName(r) === mark.region)) continue;
    if (mark.biome && !regionBiomeNames(regions.get(mark.region)).includes(mark.biome)) continue;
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
    for (const name of regionBiomeNames(regions.get(selectedRegion))) {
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
    for (const [name, detail] of choices) {
      entry(name, detail, () => chooseRegion(name)).dataset.region = name;
    }
  } else if (!families || selectedFamily || viewingUnassigned) {
    level = "Climates";
    for (const c of climates.filter(c => !families || familyOf(c) === selectedFamily)) {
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
  el("add-family").hidden = !isFamily;
  el("add-region").hidden = !selectedClimate || !!selectedBiome;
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
  const add = node("button", "+ Add climate");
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

el("add-family").onclick = () => {
  el("family-name").value = "";
  el("family-name").setCustomValidity("");
  el("new-family").showModal();
  el("family-name").focus();
};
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
  el("reconnect").hidden = !rememberedHandle || !!fileHandle || !el("compare").disabled;
}

// Chrome can store the user's file handle in IndexedDB across editor sessions.
async function lastFile(handle) {
  const db = await new Promise((resolve, reject) => {
    const request = indexedDB.open("rgen-climate-editor", 1);
    request.onupgradeneeded = () => request.result.createObjectStore("files");
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
  try {
    return await new Promise((resolve, reject) => {
      const tx = db.transaction("files", handle ? "readwrite" : "readonly");
      const store = tx.objectStore("files");
      const request = handle ? store.put(handle, location.pathname) : store.get(location.pathname);
      tx.oncomplete = () => resolve(request.result);
      tx.onabort = () => reject(tx.error);
    });
  } finally {
    db.close();
  }
}

function remember(handle) {
  rememberedHandle = handle;
  el("source").textContent = handle.name;
  el("reconnect").hidden = true;
  return lastFile(handle).catch(() => {
    el("saved-status").textContent = "File linked for this session";
  });
}

async function readLinkedFile(handle) {
  const file = await handle.getFile();
  load(JSON.parse(await file.text()), handle);
  await remember(handle);
}

el("reconnect").onclick = async () => {
  try {
    if (await rememberedHandle.requestPermission({mode:"read"}) === "granted") {
      await readLinkedFile(rememberedHandle);
    }
  } catch {
    el("error").textContent = "Could not reconnect. Use Open JSON to select the file.";
    el("error").hidden = false;
  }
};

const pickerOptions = {id: "rgen-climate-json", types: [{description: "Climate JSON", accept: {"application/json": [".json"]}}]};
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
  el("review-message").textContent = changes.length
    ? ((fileHandle || rememberedHandle) ? "File: " + (fileHandle || rememberedHandle).name : "Select the project file on first submit: " + decodeURIComponent(new URL("../../rgen/climates.json", location.href).pathname))
    : "No changes since opening the file.";
  if (projectMode && changes.length) el("review-message").textContent = "File: rgen/climates.json";
  el("submit-changes").disabled = changes.length === 0;
  el("review").showModal();
};
el("back").onclick = () => el("review").close();
el("review").oncancel = event => { if (submitting) event.preventDefault(); };
el("submit-changes").onclick = async () => {
  if (submitting) return;
  submitting = true;
  el("submit-changes").disabled = el("back").disabled = true;
  let writer;
  try {
    if (projectMode) {
      const response = await fetch("/project/climates.json", {
        method: "POST",
        headers: {"Content-Type": "application/json", "If-Match": projectRevision},
        body: formatJson(reviewed) + "\n"
      });
      if (!response.ok) throw Error(await response.text() || "Could not save to the project file.");
      projectRevision = response.headers.get("ETag");
    } else {
      const handle = fileHandle || rememberedHandle || (await window.showOpenFilePicker(pickerOptions))[0];
      if (await handle.requestPermission({mode: "readwrite"}) !== "granted") {
        throw Error("Write permission is required to submit. Your edits are still here.");
      }
      writer = await handle.createWritable({mode: "exclusive"});
      const current = JSON.parse(await (await handle.getFile()).text());
      if (differences(originalDocument, current).length) {
        throw Error("This file differs from the original. Choose the matching file or reopen the updated version before editing.");
      }
      await writer.write(formatJson(reviewed) + "\n");
      await writer.close();
      writer = null;
      fileHandle = handle;
      await remember(handle);
    }
    originalDocument = reviewed;
    el("compare").disabled = true;
    el("review").close();
    el("saved-status").textContent = "Saved to " + (projectMode ? "rgen/climates.json" : fileHandle.name);
  } catch (error) {
    if (writer) await writer.abort().catch(() => {});
    el("review-message").textContent = error.name === "AbortError"
      ? "File selection canceled. Your edits are still here." : error.message;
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
el("open").onclick = async () => {
  try {
    const options = rememberedHandle ? {...pickerOptions, startIn: rememberedHandle} : pickerOptions;
    const [handle] = await window.showOpenFilePicker(options);
    await readLinkedFile(handle);
  } catch (error) {
    if (error.name === "AbortError") return;
    el("error").textContent = "Could not open climate JSON: " + error.message;
    el("error").hidden = false;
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
requestAnimationFrame(() => resize(el("edit").offsetHeight, false));
async function restoreSource() {
  const initial = climateDocument;
  const idle = () => climateDocument === initial && el("compare").disabled && !el("review").open;
  const saved = await lastFile().catch(() => null);
  if (!idle()) return;
  if (saved) {
    rememberedHandle = saved;
    try {
      if (await saved.queryPermission({mode:"read"}) === "granted") {
        const data = JSON.parse(await (await saved.getFile()).text());
        if (idle()) {
          load(data, saved);
          el("source").textContent = saved.name;
        }
      } else if (idle()) {
        el("source").textContent = "Preview · linked file: " + saved.name;
        el("reconnect").hidden = false;
      }
    } catch {
      if (idle()) {
        rememberedHandle = null;
        el("error").textContent = "Linked file unavailable. Use Open JSON to select it again.";
        el("error").hidden = false;
      }
    }
    return;
  }
  if (location.protocol === "http:" || location.protocol === "https:") {
    try {
      const response = await fetch("../../rgen/climates.json");
      if (!response.ok) throw Error();
      const data = await response.json();
      if (idle()) load(data);
    } catch {
      if (idle()) {
        el("error").textContent = "Showing bundled climate data. Use Open JSON to load another file.";
        el("error").hidden = false;
      }
    }
  }
}
if (projectMode) {
  el("open").hidden = true;
  el("source").textContent = "rgen/climates.json";
  fetch("/project/climates.json").then(async response => {
    if (!response.ok) throw Error("Could not open rgen/climates.json.");
    load(await response.json());
    projectRevision = response.headers.get("ETag");
  }).catch(error => {
    el("error").textContent = error.message;
    el("error").hidden = false;
  });
} else {
  el("project-link").hidden = location.protocol !== "file:";
  load(JSON.parse(el("initial-data").textContent));
  restoreSource();
}
