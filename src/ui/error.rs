use maud::{Html, html};

use crate::ui::layout::page;

pub fn not_found_page() -> Html {
    page(
        "Enlace no encontrado · Amigo invisible",
        html! {},
        html! {
            section class="error" {
                h1 { "No encontramos este enlace" }
                p class="entradilla" {
                    "Revisa que esté completo. Si lo copiaste a mano, pide de nuevo el enlace a quien organizó el sorteo."
                }
                p class="volver" {
                    a href="/" { "Volver al inicio" }
                }
            }
        },
    )
}

pub fn error_page() -> Html {
    page(
        "Algo salió mal · Amigo invisible",
        html! {},
        html! {
            section class="error" {
                h1 { "Algo salió mal" }
                p class="entradilla" {
                    "No pudimos completar la operación. Vuelve a intentarlo en unos minutos."
                }
                p class="volver" {
                    a href="/" { "Volver al inicio" }
                }
            }
        },
    )
}
