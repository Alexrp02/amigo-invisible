use maud::{Html, html};

use crate::ids::AssignmentToken;
use crate::ui::layout::page;
use crate::ui::waves::TileWave;

pub struct PlayerLinkView {
    pub player_name: String,
    pub url: String,
    pub token: AssignmentToken,
}

pub fn results_page(links: &[PlayerLinkView]) -> Html {
    page(
        "Enlaces del sorteo · Amigo invisible",
        html! {},
        html! {
            section class="resultado" {
                h1 { "Sorteo hecho" }
                p class="entradilla" {
                    "Ya solo queda repartir los enlaces. Cada persona verá únicamente a quién le toca regalar."
                }
                @if links.is_empty() {
                    p class="nota" { "Este sorteo no tiene participantes." }
                } @else {
                    p class="instruccion-copia" id="instruccion-copia" {
                        "Toca el nombre de una persona para copiar su enlace."
                    }
                    ol
                        class="rejilla-jugadores"
                        aria-label="Jugadores"
                        aria-describedby="instruccion-copia"
                    {
                        @for link in links {
                            @let button_label = format!("Copiar enlace de {}", link.player_name);
                            @let input_label = format!("Enlace de {}", link.player_name);
                            @let wave = TileWave::for_token(&link.token);
                            li class="jugador-celda" {
                                button
                                    type="button"
                                    class="jugador"
                                    data-url=(link.url)
                                    data-nombre=(link.player_name)
                                    aria-label=(button_label)
                                {
                                    svg
                                        class="jugador-fondo"
                                        viewBox="0 0 160 100"
                                        preserveAspectRatio="none"
                                        aria-hidden="true"
                                        focusable="false"
                                        data-wave-count=(wave.wave_count)
                                        data-amplitude=(wave.amplitude)
                                        data-corner-radius=(wave.corner_radius)
                                        data-phase=(wave.phase)
                                        data-secondary-phase=(wave.secondary_phase)
                                        data-speed=(wave.speed)
                                    {
                                        path d=(wave.path(0.0)) {}
                                    }
                                    span class="jugador-nombre" title=(link.player_name) { (link.player_name) }
                                    span class="jugador-indicador" aria-hidden="true" {
                                        "Copiar enlace"
                                    }
                                }
                                div class="jugador-enlace" hidden {
                                    p class="jugador-aviso" {
                                        "No se pudo copiar. Selecciona el enlace y cópialo a mano."
                                    }
                                    input
                                        class="jugador-url"
                                        type="text"
                                        readonly
                                        value=(link.url)
                                        aria-label=(input_label);
                                }
                            }
                        }
                    }
                    p class="estado-copia" id="estado-copia" role="status" {}
                }
                p class="nota" {
                    "Guarda esta página para ti. Aquí están todos los enlaces; a los demás envíales solo el suyo."
                }
                p class="volver" {
                    a href="/" { "Hacer otro sorteo" }
                }
            }
        },
    )
}
