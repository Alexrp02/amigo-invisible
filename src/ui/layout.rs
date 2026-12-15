use maud::{DOCTYPE, Html, html};

pub fn page(title: &str, content: Html) -> Html {
    html! {
        (DOCTYPE)
        html lang="es" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                link rel="icon" href="data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20viewBox='0%200%2032%2032'%3E%3Ccircle%20cx='16'%20cy='16'%20r='11'%20fill='%23b42318'/%3E%3C/svg%3E";
                link rel="stylesheet" href="/estaticos/estilo.css";
                script src="/estaticos/app.js" defer {}
            }
            body {
                header class="cabecera" {
                    a class="marca" href="/" { "Amigo invisible" }
                }
                main class="contenido" {
                    (content)
                }
            }
        }
    }
}
