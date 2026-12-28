"use strict";
const el = id => document.getElementById(id);
const palette = ["#dceefa","#9fcfe7","#bab1da","#dbc5a6","#ead080","#a5d7c2","#c1dc96","#70b6aa","#edb5a2","#f2a353","#94c5d8","#dbdf82","#9bc780","#58b48b"];
let table, climates, regions, selectedFamily, selectedClimate, selectedRegion, selectedBiome;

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
function load(data) {
  const t = data.find(s => s.type === "climate_table");
  const cs = data.find(s => s.type === "climates")?.climates;
  const rs = data.find(s => s.type === "ecoregions")?.ecoregions;
  if (!Array.isArray(cs) || !Array.isArray(rs) || !t?.raw_climate_table?.length ||
      !t.raw_climate_table.every(row => Array.isArray(row) && row.length === t.raw_climate_table[0].length) ||
      !cs.every(c => typeof c.name === "string" && typeof c.key === "string" && Array.isArray(c.ecoregions)) ||
      !Number.isFinite(t.default_curve_value)) throw Error("Invalid climate data");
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
      const masked = enabled && h > Math.round(2 + 13 * (t / 15) ** k);
      const climate = keys.get(key);
      if (masked || !climate) {
        cell.className = masked ? "masked" : "blank";
        cell.title = masked ? "Outside Magnus curve" : "Unassigned";
      } else {
        cell.textContent = key; cell.title = climate.name; cell.dataset.key = key;
        paint(cell, climate);
      }
    });
  });
}
function chooseClimate(c) {
  selectedClimate = c; selectedFamily = c.family || c.name;
  selectedRegion = selectedBiome = null; renderHierarchy();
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
  crumb(families ? "Families" : "Climates", () => { selectedFamily = selectedClimate = selectedRegion = selectedBiome = null; });
  if (families && selectedFamily) crumb(selectedFamily, () => { selectedClimate = selectedRegion = selectedBiome = null; });
  if (selectedClimate) crumb(selectedClimate.name, () => { selectedRegion = selectedBiome = null; });
  if (selectedRegion) crumb(selectedRegion, () => { selectedBiome = null; });
  if (selectedBiome) path.append(node("span","/"), node("strong",selectedBiome));
  function entry(name, detail, open, climate) {
    const button = node("button"); button.className = "entry"; entries.append(button);
    if (climate) {
      const key = node("b",climate.key); button.append(key); paint(key,climate);
    }
    button.append(node("span",name), node("small",detail));
    button.onclick = open;
  }
  let level;
  if (selectedBiome) { level = selectedBiome; }
  else if (selectedRegion) {
    level = "Biomes";
    for (const item of regions.get(selectedRegion)?.biomes || []) {
      const name = typeof item === "string" ? item : item.name;
      entry(name, "", () => { selectedBiome = name; renderHierarchy(); });
    }
    if (!entries.childElementCount) {
      const p = node("p","No biome references defined."); p.className = "empty"; entries.append(p);
    }
  } else if (selectedClimate) {
    level = "Ecoregions";
    for (const name of new Set([...selectedClimate.ecoregions, ...(selectedClimate.also_eligible || [])])) {
      entry(name, selectedClimate.ecoregions.includes(name) ? "" : "Also eligible",
        () => { selectedRegion = name; renderHierarchy(); });
    }
  } else if (!families || selectedFamily) {
    level = "Climates";
    for (const c of climates.filter(c => !families || (c.family || c.name) === selectedFamily)) {
      entry(c.name, "", () => chooseClimate(c), c);
    }
  } else {
    level = "Families";
    for (const family of new Set(climates.map(c => c.family || c.name))) {
      const count = climates.filter(c => (c.family || c.name) === family).length;
      entry(family, count + (count === 1 ? " climate" : " climates"),
        () => { selectedFamily = family; renderHierarchy(); });
    }
  }
  el("level").textContent = level;
  el("count").textContent = selectedBiome ? "" : String(entries.querySelectorAll("button").length);
}
el("grid").onclick = event => {
  const key = event.target.dataset.key;
  if (key) chooseClimate(climates.find(c => c.key === key));
};
el("families").onchange = () => {
  selectedFamily = selectedClimate ? selectedClimate.family || selectedClimate.name : null;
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
  }
  renderGrid();
};
el("k").oninput = renderGrid;
el("file").onchange = async event => {
  const file = event.target.files[0];
  if (!file) return;
  try { load(JSON.parse(await file.text())); }
  catch { el("error").textContent = "Could not load " + file.name + ". Choose a climate JSON file."; el("error").hidden = false; }
  event.target.value = "";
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
load(JSON.parse(el("initial-data").textContent));
if (location.protocol === "http:" || location.protocol === "https:") {
  fetch("../../rgen/climates.json").then(r => {
    if (!r.ok) throw Error();
    return r.json();
  }).then(load).catch(() => {
    el("error").textContent = "Showing bundled climate data. Use Open JSON to load another file."; el("error").hidden = false;
  });
}
