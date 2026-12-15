use maud::{Html, html};

use crate::ui::layout::page;

pub struct PlayerLinkView {
    pub player_name: String,
    pub url: String,
}

pub fn results_page(links: &[PlayerLinkView]) -> Html {
    page(
        "Enlaces del sorteo · Amigo invisible",
        html! {
            section class="resultado" {
                h1 { "Sorteo hecho" }
                p class="entradilla" {
                    "Ya solo queda repartir los enlaces. Cada persona verá únicamente a quién le toca regalar."
                }
                p class="nota" {
                    "Guarda esta página para ti. Aquí están todos los enlaces; a los demás envíales solo el suyo."
                }
                @if links.is_empty() {
                    p class="nota" { "Este sorteo no tiene participantes." }
                } @else {
                    ol class="lista-enlaces" {
                        @for (index, link) in links.iter().enumerate() {
                            @let position = index + 1;
                            @let input_id = format!("enlace-{position}");
                            @let status_id = format!("estado-{position}");
                            li class="jugador" {
                                label class="jugador-nombre" for=(input_id.as_str()) { (link.player_name) }
                                div class="jugador-fila" {
                                    input id=(input_id.as_str()) class="jugador-enlace" type="text" readonly value=(link.url);
                                    button type="button" class="boton-copiar" data-url=(link.url) aria-describedby=(status_id.as_str()) {
                                        "Copiar enlace"
                                        span class="solo-lectores" { " de " (link.player_name) }
                                    }
                                }
                                p class="estado-copia" id=(status_id.as_str()) role="status" {}
                            }
                        }
                    }
                }
                p class="volver" {
                    a href="/" { "Hacer otro sorteo" }
                }
            }
        },
    )
}
