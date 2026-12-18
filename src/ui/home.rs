use maud::{Html, html};

use crate::ui::layout::page;
use crate::validation::{DEFAULT_PLAYERS, MAX_NAME_LENGTH, MAX_PLAYERS, MIN_PLAYERS};

pub struct HomeView {
    pub count: usize,
    pub names: Vec<String>,
    pub restrictions: Vec<(usize, usize)>,
    pub error: Option<&'static str>,
}

impl HomeView {
    pub fn initial() -> Self {
        Self {
            count: DEFAULT_PLAYERS,
            names: vec![String::new(); DEFAULT_PLAYERS],
            restrictions: Vec::new(),
            error: None,
        }
    }

    pub fn initial_with_error(error: &'static str) -> Self {
        Self {
            error: Some(error),
            ..Self::initial()
        }
    }

    pub fn after_error_with_restrictions(
        raw_names: &[String],
        restrictions: Vec<(usize, usize)>,
        error: &'static str,
    ) -> Self {
        let count = raw_names.len().clamp(MIN_PLAYERS, MAX_PLAYERS);
        let names = (0..count)
            .map(|index| raw_names.get(index).cloned().unwrap_or_default())
            .collect();

        let mut normalized: Vec<(usize, usize)> = restrictions
            .into_iter()
            .filter_map(|(first, second)| normalized_pair(first, second, count))
            .collect();
        normalized.sort_unstable();
        normalized.dedup();

        Self {
            count,
            names,
            restrictions: normalized,
            error: Some(error),
        }
    }

    fn trimmed_name(&self, index: usize) -> Option<&str> {
        let name = self.names.get(index)?.trim();
        if name.is_empty() { None } else { Some(name) }
    }

    fn display_name(&self, index: usize) -> String {
        match self.trimmed_name(index) {
            Some(name) => name.to_owned(),
            None => format!("Persona {}", index + 1),
        }
    }

    fn partners_for(&self, index: usize) -> Vec<String> {
        let mut partners: Vec<String> = self
            .restrictions
            .iter()
            .filter_map(|&(first, second)| {
                if first == index {
                    Some(second)
                } else if second == index {
                    Some(first)
                } else {
                    None
                }
            })
            .map(|other| self.display_name(other))
            .collect();
        partners.sort();
        partners.dedup();
        partners
    }

    fn restriction_inputs(&self) -> Vec<(usize, String)> {
        let mut entries = Vec::new();
        for &(first, second) in &self.restrictions {
            if let Some(second_name) = self.trimmed_name(second) {
                entries.push((first, second_name.to_owned()));
            }
            if let Some(first_name) = self.trimmed_name(first) {
                entries.push((second, first_name.to_owned()));
            }
        }
        entries
    }
}

fn normalized_pair(first: usize, second: usize, count: usize) -> Option<(usize, usize)> {
    if first == second || first >= count || second >= count {
        return None;
    }
    Some(if first < second {
        (first, second)
    } else {
        (second, first)
    })
}

fn summarize(partners: &[String]) -> String {
    if partners.len() <= 3 {
        return partners.join(", ");
    }
    format!(
        "{}, {} y {} más",
        partners[0],
        partners[1],
        partners.len() - 3
    )
}

pub fn error_banner(message: &str) -> Html {
    html! {
        p class="aviso-error" role="alert" { (message) }
    }
}

pub fn home_page(view: &HomeView, base_url: &str) -> Html {
    let canonical_url = format!("{base_url}/");
    let structured_data = serde_json::json!({
        "@context": "https://schema.org",
        "@type": "WebSite",
        "name": "Sorteo amigo invisible",
        "url": canonical_url.as_str(),
    });
    let extra_head = html! {
        link rel="canonical" href=(canonical_url);
        script type="application/ld+json" { (structured_data) }
    };
    page(
        "Amigo invisible",
        extra_head,
        html! {
            section class="portada" {
                h1 { "¿Quién regala a quién?" }
                p class="entradilla" {
                    "Escribe los nombres de quienes juegan. La página hace el sorteo y reparte un enlace a cada persona."
                }
                div id="aviso-sorteo" class="aviso-sorteo" aria-live="polite" {
                    @if let Some(error) = view.error {
                        (error_banner(error))
                    }
                }
                form
                    id="formulario-sorteo"
                    class="sorteo"
                    method="post"
                    action="/partidas"
                    hx-post="/partidas"
                    hx-status:400="target:#aviso-sorteo swap:innerHTML"
                    hx-status:4xx="swap:none"
                    hx-status:5xx="swap:none"
                {
                    div class="control-numero" {
                        label for="numero-jugadores" { "¿Cuántos juegan?" }
                        div class="paso" {
                            button type="button" id="boton-menos" class="boton-paso" aria-label="Quitar una persona" { "−" }
                            input type="number" id="numero-jugadores" class="numero" min=(MIN_PLAYERS) max=(MAX_PLAYERS) value=(view.count) inputmode="numeric" autocomplete="off";
                            button type="button" id="boton-mas" class="boton-paso" aria-label="Añadir una persona" { "+" }
                        }
                    }
                    fieldset class="campo-nombres" {
                        legend { "Nombres" }
                        div id="lista-nombres" class="lista-nombres" {
                            @for (index, name) in view.names.iter().enumerate() {
                                (name_field(index + 1, name, &view.partners_for(index)))
                            }
                        }
                    }
                    div id="restricciones-ocultas" class="restricciones-ocultas" {
                        @for (source, target) in view.restriction_inputs() {
                            input type="hidden" name=(format!("prohibido_{source}")) value=(target);
                        }
                    }
                    button type="submit" class="boton-principal" { "Hacer el sorteo" }
                }
                template id="plantilla-nombre" {
                    (name_field(1, "", &[]))
                }
                dialog id="dialogo-restricciones" class="dialogo-restricciones" aria-labelledby="titulo-restricciones" {
                    div class="dialogo-contenido" {
                        h2 id="titulo-restricciones" {
                            "Restricciones de "
                            span id="restricciones-nombre-jugador" {}
                        }
                        p class="nota-restricciones" {
                            "Marca a las personas con las que no puede coincidir. La restricción se aplica en ambos sentidos."
                        }
                        fieldset class="campo-restricciones-dialogo" {
                            legend { "No puede coincidir con" }
                            div id="lista-restricciones" class="lista-restricciones" {}
                            p id="restricciones-vacio" class="nota-restricciones" hidden {
                                "No hay otras personas con nombre en el sorteo."
                            }
                        }
                        div class="acciones-dialogo" {
                            button type="button" id="guardar-restricciones" class="boton-principal boton-dialogo" { "Guardar" }
                            button type="button" id="cerrar-restricciones" class="boton-secundario" { "Cancelar" }
                        }
                    }
                }
                template id="plantilla-restriccion" {
                    label class="opcion-restriccion" {
                        input type="checkbox" value="";
                        span {}
                    }
                }
            }
        },
    )
}

fn name_field(position: usize, value: &str, partners: &[String]) -> Html {
    let id = format!("nombre-{position}");
    let display_name = {
        let trimmed = value.trim();
        if trimmed.is_empty() {
            format!("Persona {position}")
        } else {
            trimmed.to_owned()
        }
    };
    let has_partners = !partners.is_empty();
    let summary = summarize(partners);
    let button_text = if has_partners {
        format!("Evita a {summary}")
    } else {
        "Añadir restricciones".to_owned()
    };
    let button_class = if has_partners {
        "boton-restricciones con-restricciones"
    } else {
        "boton-restricciones"
    };
    let button_title = if has_partners {
        format!(
            "No puede coincidir con {}. Cambiar restricciones",
            partners.join(", ")
        )
    } else {
        format!("Añadir restricciones para {display_name}")
    };
    let action_label = if has_partners {
        button_text.as_str()
    } else {
        "añadir restricciones"
    };
    let button_label = format!("Restricciones de {display_name}: {action_label}");
    html! {
        div class="campo-nombre" {
            label for=(id.as_str()) { "Persona " (position) }
            input type="text" id=(id.as_str()) name="nombre" value=(value) maxlength=(MAX_NAME_LENGTH) autocomplete="off" required;
            button
                type="button"
                class=(button_class)
                title=(button_title)
                aria-haspopup="dialog"
                aria-controls="dialogo-restricciones"
                aria-label=(button_label)
            {
                (button_text)
            }
        }
    }
}
