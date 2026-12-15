(() => {
  setupRestrictions();
})();

function setupRestrictions() {
  const form = document.getElementById("formulario-sorteo");
  const list = document.getElementById("lista-nombres");
  const hiddenContainer = document.getElementById("restricciones-ocultas");
  const dialog = document.getElementById("dialogo-restricciones");
  const dialogName = document.getElementById("restricciones-nombre-jugador");
  const optionsContainer = document.getElementById("lista-restricciones");
  const emptyMessage = document.getElementById("restricciones-vacio");
  const saveButton = document.getElementById("guardar-restricciones");
  const cancelButton = document.getElementById("cerrar-restricciones");
  const template = document.getElementById("plantilla-restriccion");

  if (
    !(form instanceof HTMLFormElement) ||
    !(list instanceof HTMLElement) ||
    !(hiddenContainer instanceof HTMLElement) ||
    !(dialog instanceof HTMLElement) ||
    typeof dialog.showModal !== "function" ||
    !(dialogName instanceof HTMLElement) ||
    !(optionsContainer instanceof HTMLElement) ||
    !(emptyMessage instanceof HTMLElement) ||
    !(saveButton instanceof HTMLButtonElement) ||
    !(cancelButton instanceof HTMLButtonElement) ||
    !(template instanceof HTMLTemplateElement)
  ) {
    return;
  }

  const optionTemplate = template.content.querySelector(".opcion-restriccion");
  if (!(optionTemplate instanceof HTMLElement)) {
    return;
  }

  // Symmetric pairs of player indices, stored with the smaller index first.
  const pairs = new Set();
  let activeIndex = null;

  function getFields() {
    return Array.from(list.children).filter((child) => child instanceof HTMLElement);
  }

  function getNameInputs() {
    return getFields().map((field) => {
      const input = field.querySelector("input[name='nombre']");
      return input instanceof HTMLInputElement ? input : null;
    });
  }

  function getNames() {
    return getNameInputs().map((input) => (input === null ? "" : input.value.trim()));
  }

  function pairKey(first, second) {
    return first < second ? `${first}:${second}` : `${second}:${first}`;
  }

  function pairParts(key) {
    const separator = key.indexOf(":");
    return [Number(key.slice(0, separator)), Number(key.slice(separator + 1))];
  }

  function hydrateFromHiddenInputs() {
    const names = getNames();
    for (const input of hiddenContainer.querySelectorAll("input[type='hidden']")) {
      if (!(input instanceof HTMLInputElement)) {
        continue;
      }
      const match = /^prohibido_(\d+)$/.exec(input.name);
      if (match === null) {
        continue;
      }
      const source = Number(match[1]);
      if (source >= names.length) {
        continue;
      }
      const targetName = input.value.trim();
      if (targetName === "") {
        continue;
      }
      const target = names.findIndex(
        (name, index) => index !== source && name === targetName,
      );
      if (target === -1) {
        continue;
      }
      pairs.add(pairKey(source, target));
    }
  }

  function prunePairs() {
    const count = getFields().length;
    for (const key of Array.from(pairs)) {
      const [first, second] = pairParts(key);
      if (first >= count || second >= count || first === second) {
        pairs.delete(key);
      }
    }
  }

  function getPartners(index, names) {
    const partners = [];
    for (const key of pairs) {
      const [first, second] = pairParts(key);
      let other = -1;
      if (first === index) {
        other = second;
      } else if (second === index) {
        other = first;
      }
      if (other < 0 || other >= names.length) {
        continue;
      }
      const name = names[other];
      if (name === "" || partners.includes(name)) {
        continue;
      }
      partners.push(name);
    }
    partners.sort((left, right) => left.localeCompare(right, "es"));
    return partners;
  }

  function summarize(partners) {
    if (partners.length <= 3) {
      return partners.join(", ");
    }
    return `${partners[0]}, ${partners[1]} y ${partners.length - 3} más`;
  }

  function appendHidden(name, value) {
    const input = document.createElement("input");
    input.type = "hidden";
    input.name = name;
    input.value = value;
    hiddenContainer.append(input);
  }

  function syncHiddenInputs() {
    const names = getNames();
    hiddenContainer.replaceChildren();

    const keys = Array.from(pairs).sort((left, right) => {
      const [leftFirst, leftSecond] = pairParts(left);
      const [rightFirst, rightSecond] = pairParts(right);
      return leftFirst - rightFirst || leftSecond - rightSecond;
    });

    for (const key of keys) {
      const [first, second] = pairParts(key);
      const firstName = names[first] ?? "";
      const secondName = names[second] ?? "";
      if (secondName !== "") {
        appendHidden(`prohibido_${first}`, secondName);
      }
      if (firstName !== "") {
        appendHidden(`prohibido_${second}`, firstName);
      }
    }
  }

  function updateSummaries() {
    const names = getNames();
    getFields().forEach((field, index) => {
      const button = field.querySelector(".boton-restricciones");
      if (!(button instanceof HTMLButtonElement)) {
        return;
      }
      const displayName = names[index] === "" ? `Persona ${index + 1}` : names[index];
      const partners = getPartners(index, names);

      if (partners.length === 0) {
        button.textContent = "Añadir restricciones";
        button.classList.remove("con-restricciones");
        button.title = `Añadir restricciones para ${displayName}`;
        button.setAttribute(
          "aria-label",
          `Restricciones de ${displayName}: añadir restricciones`,
        );
        return;
      }

      const full = partners.join(", ");
      button.textContent = `Evita a ${summarize(partners)}`;
      button.classList.add("con-restricciones");
      button.title = `No puede coincidir con ${full}. Cambiar restricciones`;
      button.setAttribute(
        "aria-label",
        `Restricciones de ${displayName}: no puede coincidir con ${full}. Cambiar restricciones`,
      );
    });
  }

  function renderAll() {
    syncHiddenInputs();
    updateSummaries();
  }

  function openDialog(index) {
    if (dialog.open) {
      return;
    }
    const names = getNames();
    const displayName = names[index] === "" ? `Persona ${index + 1}` : names[index];
    activeIndex = index;
    dialogName.textContent = displayName;
    optionsContainer.replaceChildren();

    let optionCount = 0;
    names.forEach((name, otherIndex) => {
      if (otherIndex === index || name === "") {
        return;
      }
      const option = optionTemplate.cloneNode(true);
      const checkbox = option.querySelector("input[type='checkbox']");
      const label = option.querySelector("span");
      if (!(checkbox instanceof HTMLInputElement) || !(label instanceof HTMLElement)) {
        return;
      }
      checkbox.value = String(otherIndex);
      checkbox.checked = pairs.has(pairKey(index, otherIndex));
      checkbox.id = `restriccion-${otherIndex}`;
      label.textContent = name;
      optionsContainer.append(option);
      optionCount += 1;
    });

    emptyMessage.hidden = optionCount > 0;
    saveButton.disabled = false;
    dialog.showModal();
  }

  function saveDialog() {
    if (activeIndex === null) {
      return;
    }
    const index = activeIndex;

    for (const key of Array.from(pairs)) {
      const [first, second] = pairParts(key);
      if (first === index || second === index) {
        pairs.delete(key);
      }
    }
    for (const checkbox of optionsContainer.querySelectorAll("input[type='checkbox']")) {
      if (!(checkbox instanceof HTMLInputElement) || !checkbox.checked) {
        continue;
      }
      const other = Number(checkbox.value);
      if (!Number.isInteger(other) || other === index) {
        continue;
      }
      pairs.add(pairKey(index, other));
    }

    renderAll();
    dialog.close();
  }

  list.addEventListener("click", (event) => {
    if (!(event.target instanceof Element)) {
      return;
    }
    const button = event.target.closest(".boton-restricciones");
    if (!(button instanceof HTMLButtonElement)) {
      return;
    }
    const field = button.closest(".campo-nombre");
    if (!(field instanceof HTMLElement)) {
      return;
    }
    const index = getFields().indexOf(field);
    if (index < 0) {
      return;
    }
    openDialog(index);
  });

  list.addEventListener("input", (event) => {
    if (event.target instanceof HTMLInputElement && event.target.name === "nombre") {
      renderAll();
    }
  });

  const observer = new MutationObserver(() => {
    prunePairs();
    renderAll();
  });
  observer.observe(list, { childList: true });

  saveButton.addEventListener("click", saveDialog);
  cancelButton.addEventListener("click", () => dialog.close());
  dialog.addEventListener("close", () => {
    activeIndex = null;
  });
  dialog.addEventListener("click", (event) => {
    if (event.target === dialog) {
      dialog.close();
    }
  });

  form.addEventListener("submit", () => {
    prunePairs();
    renderAll();
  });

  hydrateFromHiddenInputs();
  prunePairs();
  renderAll();
}
