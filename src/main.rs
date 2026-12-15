mod db;
mod draw;
mod ids;
mod routes;
mod ui;
mod validation;

use std::env;
use std::error::Error;
use std::net::SocketAddr;

use crate::routes::AppState;

type BoxError = Box<dyn Error + Send + Sync>;

#[tokio::main]
async fn main() -> Result<(), BoxError> {
    let bind_addr = env::var("BIND_ADDR")
        .unwrap_or_else(|_| "0.0.0.0:3000".to_owned())
        .parse::<SocketAddr>()?;
    let database_url =
        env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite://amigo-invisible.db".to_owned());
    let base_url = env::var("BASE_URL")
        .ok()
        .map(|value| value.trim().trim_end_matches('/').to_owned())
        .filter(|value| !value.is_empty());

    let pool = db::connect(&database_url).await?;
    let app = routes::router(AppState::new(pool, base_url));
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;

    println!(
        "Amigo invisible escuchando en http://{}",
        listener.local_addr()?
    );

    axum::serve(listener, app).await?;
    Ok(())
}
