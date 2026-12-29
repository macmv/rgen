"use strict";

const frozenMixes = new WeakMap();

function renderClimateMix(body, climate) {
  const refs = climate.ecoregions;
  const names = refs.map(refName);
  const total = 100;
  const weights = refs.map(ref => ref.percentage);
  let shares;
  if (weights.some(n => !Number.isFinite(n) || n < 0) ||
      Math.abs(weights.reduce((sum, n) => sum + n, 0) - total) > 0.005) {
    shares = names.map((_, i) => Math.floor(total / names.length) + Number(i < total % names.length));
  } else {
    // Preserve older fractional mixes by assigning spare points to the largest remainders.
    shares = weights.map(Math.floor);
    const remaining = total - shares.reduce((sum, n) => sum + n, 0);
    const ranked = weights.map((weight, i) => ({i, remainder: weight - shares[i]}))
      .sort((a, b) => b.remainder - a.remainder);
    for (const {i} of ranked.slice(0, remaining)) shares[i]++;
  }
  const colors = ["#54a58a", "#c783b8", "#e69a53", "#648ebc", "#beb457", "#9076b9"];
  const colorAt = i => colors[i] || 'hsl(' + (i * 137.5 % 360) + ' 48% 56%)';
  const mix = node("div"), ring = node("div"), controls = node("div"), slider = node("div");
  mix.className = "mix-editor";
  ring.className = "mix-ring";
  ring.setAttribute("role", "group");
  const chart = node("div"), freeze = node("button", "Freeze"), status = node("small");
  chart.className = "mix-chart";
  freeze.className = "mix-freeze";
  status.setAttribute("role", "status");
  chart.append(ring, freeze, status);
  const handles = [];
  slider.className = "mix-slider";
  mix.append(chart, controls);
  renderGeographicBiomes(mix, new Set([...names, ...(climate.also_eligible || []).map(refName)]));
  body.append(mix);
  const inputs = [];
  const available = [...regions.keys()].filter(name => !names.includes(name));
  function save() {
    climate.ecoregions = names.map((name, i) => ({
      ...(typeof refs[i] === "object" && refs[i].name === name ? refs[i] : {}),
      name, percentage: shares[i]
    }));
    updateReviewButton();
  }
  function repaint() {
    let end = 0;
    const stops = shares.map((share, i) => {
      const start = end;
      end += share;
      if (!frozenMixes.has(climate)) inputs[i].value = share;
      if (handles[i]) {
        const angle = end / total * 2 * Math.PI;
        handles[i].style.left = (50 + 36 * Math.sin(angle)) + "%";
        handles[i].style.top = (50 - 36 * Math.cos(angle)) + "%";
        handles[i].setAttribute("aria-valuemin", start);
        handles[i].setAttribute("aria-valuemax", (end + shares[i + 1]));
        handles[i].setAttribute("aria-valuenow", end);
        handles[i].setAttribute("aria-valuetext", names[i] + " " + share + "%, " + names[i+1] + " " + shares[i+1] + "%");
      }
      return colorAt(i) + " " + start + "% " + end + "%";
    });
    ring.style.background = stops.length ? "conic-gradient(" + stops.join(",") + ")" : "var(--line)";
    ring.title = names.map((name, i) => name + " " + shares[i] + "%").join(", ");
    ring.setAttribute("aria-label", ring.title || "Empty ecoregion mix");
    for (const row of el("entries").querySelectorAll("[data-region]")) {
      const i = names.indexOf(row.dataset.region);
      if (i >= 0) row.querySelector("small").textContent = shares[i] + "%";
    }
  }
  function boundaries() {
    let sum = 0;
    return shares.slice(0, -1).map(share => (sum += share));
  }
  function pick(name) {
    const select = node("select");
    select.setAttribute("aria-label", name ? "Replace " + name : "Ecoregion to add");
    select.add(new Option(name || "Choose an ecoregion…", name || ""));
    for (const other of available) select.add(new Option(other, other));
    return select;
  }
  function assign(index, name) {
    names[index] = name;
    if (climate.also_eligible?.includes(name)) {
      climate.also_eligible = climate.also_eligible.filter(other => other !== name);
    }
    save();
    renderHierarchy();
  }
  names.forEach((name, i) => {
    const row = node("div"), swatch = node("i"), select = pick(name), input = node("input");
    row.className = "mix-row";
    swatch.style.background = colorAt(i);
    select.onchange = () => assign(i, select.value);
    input.type = "number";
    input.min = 0; input.max = 100; input.step = 1;
    input.disabled = names.length === 1;
    input.setAttribute("aria-label", name + " chance in percent");
    inputs.push(input);
    input.oninput = () => {
      const draft = frozenMixes.get(climate);
      if (!draft) return;
      draft[i] = input.value;
      updateTotal();
    };
    input.onchange = () => {
      if (frozenMixes.has(climate)) return;
      if (!input.value || !input.validity.valid) { repaint(); return; }
      let delta = input.valueAsNumber - shares[i];
      shares[i] += delta;
      for (let offset = 1; delta && offset < shares.length; offset++) {
        const j = (i + offset) % shares.length;
        const transfer = Math.min(delta, shares[j]);
        shares[j] -= transfer;
        delta -= transfer;
      }
      slider.noUiSlider.set(boundaries());
      save();
      repaint();
    };
    const remove = node("button", "🗑");
    remove.className = "remove-member";
    remove.disabled = names.length === 1;
    remove.setAttribute("aria-label", "Remove " + name);
    remove.onclick = () => {
      const [released] = shares.splice(i, 1);
      names.splice(i, 1);
      shares[Math.min(i, shares.length - 1)] += released;
      save();
      renderHierarchy();
    };
    const jump = node("button", "→");
    jump.title = "Open " + name;
    jump.setAttribute("aria-label", jump.title);
    jump.onclick = () => {
      chooseRegion(name);
      el("path").lastElementChild.focus();
    };
    row.append(swatch, select, input, node("span", "%"), remove, jump);
    controls.append(row);
  });
  if (names.length > 1) {
    controls.append(slider);
    noUiSlider.create(slider, {
      start: boundaries(), range: {min: 0, max: 100}, step: 1,
      ariaFormat: { to: value => String(Math.round(value)), from: Number },
      connect: names.map(() => true),
      handleAttributes: names.slice(1).map((name, i) => ({"aria-label": names[i] + " / " + name + " divider"}))
    });
    slider.querySelectorAll(".noUi-connect").forEach((part, i) => part.style.background = colorAt(i));
    slider.noUiSlider.on("slide", (_values, _handle, positions) => {
      const ends = [...positions.map(Math.round), total];
      shares = ends.map((end, i) => end - (ends[i - 1] || 0));
      save();
      repaint();
    });
  }
  const add = node("button", "+ Add ecoregion");
  add.disabled = !available.length;
  add.onclick = () => {
    const select = pick("");
    add.hidden = true;
    select.className = "mix-add-picker";
    controls.append(select);
    select.focus();
    select.onchange = () => {
      if (!select.value) return;
      shares.push(names.length ? 0 : total);
      assign(names.length, select.value);
    };
  };
  controls.append(add);
  function updateTotal() {
    const valid = inputs.every(input => input.value !== "" && input.validity.valid);
    const sum = inputs.reduce((sum, input) => sum + input.valueAsNumber, 0);
    freeze.disabled = !valid || sum !== total;
    status.textContent = valid ? "Total " + sum + "%" +
      (sum < total ? " · Add " : sum > total ? " · Remove " : "") +
      (sum === total ? "" : Math.abs(total - sum) + "%") : "Enter a whole percentage from 0 to 100 in each row.";
  }

  function showFreezeState() {
    const draft = frozenMixes.get(climate);
    freeze.textContent = draft ? "Unfreeze" : "Freeze";
    freeze.setAttribute("aria-pressed", String(Boolean(draft)));
    mix.classList.toggle("frozen", Boolean(draft));
    controls.querySelector(".mix-add-picker")?.remove();
    add.hidden = false;
    add.disabled = !!draft || !available.length;
    controls.querySelectorAll("select").forEach(select => select.disabled = !!draft);
    controls.querySelectorAll(".remove-member").forEach(btn => btn.disabled = !!draft || names.length === 1);
    handles.forEach(handle => handle.disabled = !!draft);
    if (slider.noUiSlider) {
      if (draft) slider.noUiSlider.disable();
      else slider.noUiSlider.enable();
    }
    inputs.forEach((input, i) => {
      input.disabled = !draft && names.length === 1;
      if (draft) input.value = draft[i];
    });
    if (draft) updateTotal();
    else { status.textContent = ""; freeze.disabled = !names.length; }
  }

  freeze.onclick = () => {
    if (frozenMixes.has(climate)) {
      updateTotal();
      if (freeze.disabled) return;
      shares = inputs.map(input => input.valueAsNumber);
      frozenMixes.delete(climate);
      slider.noUiSlider?.set(boundaries());
      save();
      repaint();
    } else {
      frozenMixes.set(climate, inputs.map(input => input.value));
    }
    showFreezeState();
    updateReviewButton();
  };

  names.slice(0, -1).forEach((name, i) => {
    const handle = node("button");
    handle.type = "button";
    handle.className = "ring-divider";
    handle.setAttribute("role", "slider");
    handle.setAttribute("aria-label", name + " / " + names[i+1] + " ring divider");
    function move(amount) {
      const change = Math.min(shares[i+1], Math.max(-shares[i], amount));
      if (!change) return;
      shares[i] += change;
      shares[i+1] -= change;
      slider.noUiSlider.set(boundaries());
      save();
      repaint();
    }
    function angle(event) {
      const box = ring.getBoundingClientRect();
      return Math.atan2(event.clientX - box.left - box.width / 2,
        box.top + box.height / 2 - event.clientY);
    }
    let lastAngle, remainder;
    handle.onpointerdown = event => {
      if (event.button !== 0 || !event.isPrimary) return;
      handle.setPointerCapture(event.pointerId);
      lastAngle = angle(event);
      remainder = 0;
    };
    handle.onpointermove = event => {
      if (!handle.hasPointerCapture(event.pointerId)) return;
      const current = angle(event), delta = current - lastAngle;
      const units = Math.atan2(Math.sin(delta), Math.cos(delta)) * total / (2 * Math.PI) + remainder;
      move(Math.round(units));
      remainder = units - Math.round(units);
      lastAngle = current;
    };
    handle.onkeydown = event => {
      const step = event.shiftKey ? 10 : 1;
      const changes = {ArrowRight: step, ArrowUp: step, ArrowLeft: -step, ArrowDown: -step,
        Home: -shares[i], End: shares[i+1]};
      if (!Object.hasOwn(changes, event.key)) return;
      event.preventDefault();
      move(changes[event.key]);
    };
    handles.push(handle);
    ring.append(handle);
  });
  repaint();
  showFreezeState();
}
