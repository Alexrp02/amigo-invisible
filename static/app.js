(() => {
  setupPlayerForm();
  setupCopyButtons();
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

function setupCopyButtons() {
  const originalLabels = new WeakMap();
  const resetTimers = new WeakMap();

  document.addEventListener("click", (event) => {
    if (!(event.target instanceof Element)) {
      return;
    }
    const button = event.target.closest(".boton-copiar");
    if (!(button instanceof HTMLButtonElement)) {
      return;
    }
    const url = button.dataset.url;
    if (url === undefined || url === "") {
      return;
    }

    const original = originalLabels.get(button) ?? button.innerHTML;
    originalLabels.set(button, original);
    const statusId = button.getAttribute("aria-describedby");
    const status = statusId === null ? null : document.getElementById(statusId);

    copyToClipboard(url).then((copied) => {
      button.textContent = copied ? "Copiado" : "No se pudo copiar";
      if (status !== null) {
        status.textContent = copied
          ? "Enlace copiado al portapapeles."
          : "No se pudo copiar. Selecciona el enlace y cópialo a mano.";
      }

      const previousTimer = resetTimers.get(button);
      if (previousTimer !== undefined) {
        window.clearTimeout(previousTimer);
      }
      const timer = window.setTimeout(() => {
        button.innerHTML = original;
        if (status !== null) {
          status.textContent = "";
        }
        originalLabels.delete(button);
        resetTimers.delete(button);
      }, 2500);
      resetTimers.set(button, timer);
    });
  });
}

async function copyToClipboard(text) {
  if (navigator.clipboard !== undefined && window.isSecureContext) {
    try {
      await navigator.clipboard.writeText(text);
      return true;
    } catch {
      return copyWithSelection(text);
    }
  }
  return copyWithSelection(text);
}

function copyWithSelection(text) {
  const textarea = document.createElement("textarea");
  textarea.value = text;
  textarea.setAttribute("readonly", "");
  textarea.style.position = "fixed";
  textarea.style.top = "0";
  textarea.style.left = "0";
  textarea.style.opacity = "0";
  document.body.append(textarea);
  textarea.select();

  let copied = false;
  try {
    copied = document.execCommand("copy");
  } catch {
    copied = false;
  }
  textarea.remove();
  return copied;
}

function setupLinkSelection() {
  document.addEventListener("focusin", (event) => {
    if (
      event.target instanceof HTMLInputElement &&
      event.target.classList.contains("jugador-enlace")
    ) {
      event.target.select();
    }
  });
}
