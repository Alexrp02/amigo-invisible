use maud::{Html, html};

use crate::ui::layout::page;
use crate::validation::{DEFAULT_PLAYERS, MAX_NAME_LENGTH, MAX_PLAYERS, MIN_PLAYERS};

pub struct HomeView {
    pub count: usize,
    pub names: Vec<String>,
    pub error: Option<&'static str>,
}

impl HomeView {
    pub fn initial() -> Self {
        Self {
            count: DEFAULT_PLAYERS,
            names: vec![String::new(); DEFAULT_PLAYERS],
            error: None,
        }
    }

    pub fn initial_with_error(error: &'static str) -> Self {
        Self {
            error: Some(error),
            ..Self::initial()
        }
    }

    pub fn after_error(raw_names: &[String], error: &'static str) -> Self {
        let count = raw_names.len().clamp(MIN_PLAYERS, MAX_PLAYERS);
        let names = (0..count)
            .map(|index| raw_names.get(index).cloned().unwrap_or_default())
            .collect();
        Self {
            count,
            names,
            error: Some(error),
        }
    }
}

pub fn home_page(view: &HomeView) -> Html {
    page(
        "Amigo invisible",
        html! {
            section class="portada" {
                h1 { "¿Quién regala a quién?" }
                p class="entradilla" {
                    "Escribe los nombres de quienes juegan. La página hace el sorteo y reparte un enlace a cada persona."
                }
                @if let Some(error) = view.error {
                    p class="aviso-error" role="alert" { (error) }
                }
                form id="formulario-sorteo" class="sorteo" method="post" action="/partidas" {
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
                                (name_field(index + 1, name))
                            }
                        }
                    }
                    button type="submit" class="boton-principal" { "Hacer el sorteo" }
                }
                template id="plantilla-nombre" {
                    (name_field(1, ""))
                }
            }
        },
    )
}

fn name_field(position: usize, value: &str) -> Html {
    let id = format!("nombre-{position}");
    html! {
        div class="campo-nombre" {
            label for=(id.as_str()) { "Persona " (position) }
            input type="text" id=(id.as_str()) name="nombre" value=(value) maxlength=(MAX_NAME_LENGTH) autocomplete="off" required;
        }
    }
}
