use maud::{Html, html};

use crate::ui::layout::page;

pub struct GiftView {
    pub player_name: String,
    pub target_name: String,
}

pub fn gift_page(view: &GiftView) -> Html {
    page(
        "Tu amigo invisible",
        html! {},
        html! {
            section class="revelacion" {
                p class="saludo" { "Hola, " (view.player_name) }
                h1 class="revelacion-titulo" {
                    "Te toca regalar a "
                    span class="revelacion-nombre" { (view.target_name) }
                }
                p class="nota" {
                    "Guarda este enlace. Si lo cierras, puedes volver a abrirlo para recordar el nombre."
                }
            }
        },
    )
}
