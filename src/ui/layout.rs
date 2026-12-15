use maud::{DOCTYPE, Html, html};

pub fn page(title: &str, content: Html) -> Html {
    html! {
        (DOCTYPE)
        html lang="es" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { (title) }
                meta
                    name="htmx-config"
                    content=(r#"{"responseHandling":[{"code":"204","swap":false},{"code":"[23]..","swap":true},{"code":"400","swap":true},{"code":"[45]..","swap":false,"error":true},{"code":"...","swap":false}]}"#);
                link rel="icon" href="data:image/svg+xml,%3Csvg%20xmlns='http://www.w3.org/2000/svg'%20viewBox='0%200%2032%2032'%3E%3Ccircle%20cx='16'%20cy='16'%20r='11'%20fill='%23b42318'/%3E%3C/svg%3E";
                link rel="stylesheet" href="/estaticos/estilo.css";
                script src="/estaticos/htmx.min.js" defer {}
                script src="/estaticos/app.js" defer {}
                script src="/estaticos/restricciones.js" defer {}
            }
            body {
                header class="cabecera" {
                    a class="marca" href="/" { "Amigo invisible" }
                }
                main class="contenido" {
                    (content)
                }
                footer class="pie" {
                    p { "© 2026 Alejandro Ramos Peña" }
                    a
                        class="pie-enlace"
                        href="https://github.com/Alexrp02/amigo-invisible"
                        target="_blank"
                        rel="noopener noreferrer"
                        aria-label="Código en GitHub"
                    {
                        svg
                            viewBox="0 0 16 16"
                            width="20"
                            height="20"
                            aria-hidden="true"
                            focusable="false"
                        {
                            path
                                fill="currentColor"
                                d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"
                            {}
                        }
                    }
                }
            }
        }
    }
}
