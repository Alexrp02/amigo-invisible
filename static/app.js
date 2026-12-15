(() => {
  setupPlayerForm();
  setupPlayerTiles();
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
