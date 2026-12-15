const TILE_VIEW_WIDTH = 160;
const TILE_VIEW_HEIGHT = 100;
const TILE_MARGIN = 8;
const TILE_POINTS = 32;

(() => {
  setupPlayerForm();
  setupPlayerTiles();
  setupTileWaves();
  setupLinkSelection();
})();

function setupPlayerForm() {
  const form = document.getElementById("formulario-sorteo");
  const numberInput = document.getElementById("numero-jugadores");
  const removeButton = document.getElementById("boton-menos");
  const addButton = document.getElementById("boton-mas");
  const list = document.getElementById("lista-nombres");
  const template = document.getElementById("plantilla-nombre");

  if (
    !(form instanceof HTMLFormElement) ||
    !(numberInput instanceof HTMLInputElement) ||
    !(removeButton instanceof HTMLButtonElement) ||
    !(addButton instanceof HTMLButtonElement) ||
    !(list instanceof HTMLElement) ||
    !(template instanceof HTMLTemplateElement)
  ) {
    return;
  }

  const fieldTemplate = template.content.querySelector(".campo-nombre");
  if (!(fieldTemplate instanceof HTMLElement)) {
    return;
  }

  const min = Number(numberInput.min);
  const max = Number(numberInput.max);

  function createNameField(position) {
    const field = fieldTemplate.cloneNode(true);
    const id = `nombre-${position}`;
    const label = field.querySelector("label");
    const input = field.querySelector("input");

    if (label instanceof HTMLLabelElement) {
      label.htmlFor = id;
      label.textContent = `Persona ${position}`;
    }
    if (input instanceof HTMLInputElement) {
      input.id = id;
      input.value = "";
    }
    return field;
  }

  function updateButtons(count) {
    removeButton.disabled = count <= min;
    addButton.disabled = count >= max;
  }

  function resizeFields(target) {
    const current = list.children.length;

    for (let position = current + 1; position <= target; position += 1) {
      list.append(createNameField(position));
    }
    for (let position = current; position > target; position -= 1) {
      const last = list.lastElementChild;
      if (last !== null) {
        last.remove();
      }
    }

    updateButtons(target);
  }

  function parseCount() {
    const value = Number.parseInt(numberInput.value, 10);
    return Number.isNaN(value) ? null : value;
  }

  function applyCount(value) {
    const clamped = Math.min(max, Math.max(min, value));
    numberInput.value = String(clamped);
    resizeFields(clamped);
  }

  removeButton.addEventListener("click", () => {
    const count = parseCount();
    applyCount((count ?? list.children.length) - 1);
  });

  addButton.addEventListener("click", () => {
    const count = parseCount();
    applyCount((count ?? list.children.length) + 1);
  });

  // While typing, only resize when the value is already valid, so clearing
  // the field to type a new number does not wipe the name inputs.
  numberInput.addEventListener("input", () => {
    const count = parseCount();
    if (count !== null && count >= min && count <= max) {
      resizeFields(count);
    }
  });

  numberInput.addEventListener("change", () => {
    const count = parseCount();
    applyCount(count ?? list.children.length);
  });

  form.addEventListener("submit", () => {
    const count = parseCount();
    if (count === null || count < min || count > max) {
      applyCount(count ?? list.children.length);
    }
  });

  updateButtons(list.children.length);
}

function setupPlayerTiles() {
  const status = document.getElementById("estado-copia");
  let activeTile = null;
  let resetTimer = null;

  function clearActiveTile() {
    if (resetTimer !== null) {
      window.clearTimeout(resetTimer);
      resetTimer = null;
    }
    if (activeTile !== null) {
      activeTile.classList.remove("esta-copiado");
      const indicator = activeTile.querySelector(".jugador-indicador");
      if (indicator instanceof HTMLElement) {
        indicator.textContent = "Copiar enlace";
      }
      activeTile = null;
    }
    if (status !== null) {
      status.textContent = "";
    }
  }

  function showFallback(tile, name) {
    const cell = tile.closest(".jugador-celda");
    if (cell instanceof HTMLElement) {
      cell.classList.add("esta-abierta");
      const panel = cell.querySelector(".jugador-enlace");
      if (panel instanceof HTMLElement) {
        panel.hidden = false;
      }
      const input = cell.querySelector(".jugador-url");
      if (input instanceof HTMLInputElement) {
        input.focus();
      }
    }
    if (status !== null) {
      status.textContent = `No se pudo copiar el enlace de ${name}. Selecciónalo y cópialo a mano.`;
    }
  }

  document.addEventListener("click", (event) => {
    if (!(event.target instanceof Element)) {
      return;
    }
    const tile = event.target.closest(".jugador");
    if (!(tile instanceof HTMLButtonElement)) {
      return;
    }
    const url = tile.dataset.url;
    const name = tile.dataset.nombre;
    if (url === undefined || url === "" || name === undefined || name === "") {
      return;
    }

    copyToClipboard(url).then((copied) => {
      clearActiveTile();
      if (!copied) {
        showFallback(tile, name);
        return;
      }

      activeTile = tile;
      tile.classList.add("esta-copiado");
      const indicator = tile.querySelector(".jugador-indicador");
      if (indicator instanceof HTMLElement) {
        indicator.textContent = "Copiado";
      }
      if (status !== null) {
        status.textContent = `Enlace de ${name} copiado al portapapeles.`;
      }
      resetTimer = window.setTimeout(clearActiveTile, 2500);
    });
  });
}

function setupTileWaves() {
  const records = [];
  const recordsByCell = new Map();

  for (const cell of document.querySelectorAll(".jugador-celda")) {
    const tile = cell.querySelector(".jugador");
    const path = cell.querySelector(".jugador-fondo path");
    if (!(tile instanceof HTMLButtonElement) || !(path instanceof SVGPathElement)) {
      continue;
    }
    const url = tile.dataset.url;
    if (url === undefined || url === "") {
      continue;
    }
    const token = url.slice(url.lastIndexOf("/") + 1);
    const record = { path, config: createWaveConfig(token) };
    records.push(record);
    recordsByCell.set(cell, record);
  }

  if (records.length === 0) {
    return;
  }

  for (const record of records) {
    drawTileWave(record, 0);
  }
  document.documentElement.classList.add("con-formas");

  const reduceMotion = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  if (reduceMotion) {
    return;
  }

  const visibleRecords = new Set();
  let frame = null;
  let lastTimestamp = null;
  let elapsed = 0;

  function tick(timestamp) {
    if (lastTimestamp !== null) {
      elapsed += Math.min((timestamp - lastTimestamp) / 1000, 0.1);
    }
    lastTimestamp = timestamp;
    for (const record of visibleRecords) {
      drawTileWave(record, elapsed);
    }
    frame = window.requestAnimationFrame(tick);
  }

  function updateLoop() {
    if (visibleRecords.size > 0 && frame === null) {
      lastTimestamp = null;
      frame = window.requestAnimationFrame(tick);
    } else if (visibleRecords.size === 0 && frame !== null) {
      window.cancelAnimationFrame(frame);
      frame = null;
    }
  }

  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        const record = recordsByCell.get(entry.target);
        if (record === undefined) {
          continue;
        }
        if (entry.isIntersecting) {
          visibleRecords.add(record);
        } else {
          visibleRecords.delete(record);
        }
      }
      updateLoop();
    },
    { rootMargin: "80px 0px" },
  );

  for (const cell of recordsByCell.keys()) {
    observer.observe(cell);
  }
}

function createWaveConfig(seedText) {
  const random = createSeededRandom(seedFromText(seedText));
  return {
    waveCount: 4 + Math.floor(random() * 3),
    amplitude: 2.4 + random() * 1.4,
    cornerRadius: 16 + random() * 8,
    phase: random() * Math.PI * 2,
    secondaryPhase: random() * Math.PI * 2,
    speed: (1.1 + random() * 0.7) * (random() < 0.5 ? -1 : 1),
  };
}

function seedFromText(text) {
  let hash = 2_166_136_261;
  for (let index = 0; index < text.length; index += 1) {
    hash ^= text.charCodeAt(index);
    hash = Math.imul(hash, 16_777_619);
  }
  return hash >>> 0;
}

function createSeededRandom(seed) {
  let state = seed >>> 0;
  return () => {
    state = (state + 1_831_568_933) >>> 0;
    let mixed = state;
    mixed = Math.imul(mixed ^ (mixed >>> 15), mixed | 1);
    mixed ^= mixed + Math.imul(mixed ^ (mixed >>> 7), mixed | 61);
    return ((mixed ^ (mixed >>> 14)) >>> 0) / 4_294_967_296;
  };
}

function drawTileWave(record, elapsed) {
  record.path.setAttribute("d", buildTilePath(record.config, elapsed));
}

function buildTilePath(config, elapsed) {
  const left = TILE_MARGIN;
  const right = TILE_VIEW_WIDTH - TILE_MARGIN;
  const top = TILE_MARGIN;
  const bottom = TILE_VIEW_HEIGHT - TILE_MARGIN;
  const radius = config.cornerRadius;
  const topLength = right - left - 2 * radius;
  const sideLength = bottom - top - 2 * radius;
  const cornerLength = (Math.PI * radius) / 2;
  const perimeter = 2 * topLength + 2 * sideLength + 4 * cornerLength;
  const waveLength = (Math.PI * 2 * config.waveCount) / perimeter;
  const travel = config.speed * elapsed;

  const topRightArcStart = topLength;
  const rightStart = topRightArcStart + cornerLength;
  const bottomRightArcStart = rightStart + sideLength;
  const bottomStart = bottomRightArcStart + cornerLength;
  const bottomLeftArcStart = bottomStart + topLength;
  const leftStart = bottomLeftArcStart + cornerLength;
  const topLeftArcStart = leftStart + sideLength;
  const halfPi = Math.PI / 2;
  const points = [];

  for (let index = 0; index < TILE_POINTS; index += 1) {
    const distance = (perimeter * index) / TILE_POINTS;
    let baseX;
    let baseY;
    let normalX;
    let normalY;

    if (distance < topRightArcStart) {
      baseX = left + radius + distance;
      baseY = top;
      normalX = 0;
      normalY = -1;
    } else if (distance < rightStart) {
      const angle = -halfPi + (distance - topRightArcStart) / radius;
      normalX = Math.cos(angle);
      normalY = Math.sin(angle);
      baseX = right - radius + radius * normalX;
      baseY = top + radius + radius * normalY;
    } else if (distance < bottomRightArcStart) {
      baseX = right;
      baseY = top + radius + (distance - rightStart);
      normalX = 1;
      normalY = 0;
    } else if (distance < bottomStart) {
      const angle = (distance - bottomRightArcStart) / radius;
      normalX = Math.cos(angle);
      normalY = Math.sin(angle);
      baseX = right - radius + radius * normalX;
      baseY = bottom - radius + radius * normalY;
    } else if (distance < bottomLeftArcStart) {
      baseX = right - radius - (distance - bottomStart);
      baseY = bottom;
      normalX = 0;
      normalY = 1;
    } else if (distance < leftStart) {
      const angle = halfPi + (distance - bottomLeftArcStart) / radius;
      normalX = Math.cos(angle);
      normalY = Math.sin(angle);
      baseX = left + radius + radius * normalX;
      baseY = bottom - radius + radius * normalY;
    } else if (distance < topLeftArcStart) {
      baseX = left;
      baseY = bottom - radius - (distance - leftStart);
      normalX = -1;
      normalY = 0;
    } else {
      const angle = Math.PI + (distance - topLeftArcStart) / radius;
      normalX = Math.cos(angle);
      normalY = Math.sin(angle);
      baseX = left + radius + radius * normalX;
      baseY = top + radius + radius * normalY;
    }

    const waveAngle = waveLength * distance - travel + config.phase;
    const offset =
      config.amplitude *
      (Math.sin(waveAngle) + 0.3 * Math.sin(2 * waveAngle + config.secondaryPhase));
    points.push({
      x: baseX + normalX * offset,
      y: baseY + normalY * offset,
    });
  }

  let pathData = `M ${formatCoordinate(points[0].x)} ${formatCoordinate(points[0].y)}`;
  for (let index = 0; index < TILE_POINTS; index += 1) {
    const previous = points[(index + TILE_POINTS - 1) % TILE_POINTS];
    const current = points[index];
    const next = points[(index + 1) % TILE_POINTS];
    const afterNext = points[(index + 2) % TILE_POINTS];
    const control1X = current.x + (next.x - previous.x) / 6;
    const control1Y = current.y + (next.y - previous.y) / 6;
    const control2X = next.x - (afterNext.x - current.x) / 6;
    const control2Y = next.y - (afterNext.y - current.y) / 6;
    pathData += ` C ${formatCoordinate(control1X)} ${formatCoordinate(control1Y)} ${formatCoordinate(control2X)} ${formatCoordinate(control2Y)} ${formatCoordinate(next.x)} ${formatCoordinate(next.y)}`;
  }
  return `${pathData} Z`;
}

function formatCoordinate(value) {
  return value.toFixed(1);
}

async function copyToClipboard(text) {
  if (navigator.clipboard === undefined) {
    return false;
  }
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

function setupLinkSelection() {
  document.addEventListener("focusin", (event) => {
    if (
      event.target instanceof HTMLInputElement &&
      event.target.classList.contains("jugador-url")
    ) {
      event.target.select();
    }
  });
}
