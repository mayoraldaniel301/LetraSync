use std::net::SocketAddr;

use axum::{response::Html, routing::get, Router};

/// Página única de la app. Va incrustada en el binario.
const INDEX_HTML: &str = include_str!("../static/index.html");

async fn index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    let app = Router::new().route("/", get(index));

    // Solo escucha en localhost: sin cuentas y sin internet.
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("No se pudo abrir http://{addr}: {e}"));

    println!("LetraSync listo en http://{addr}");
    println!("Pulsa Ctrl+C para parar.");

    axum::serve(listener, app)
        .await
        .expect("Error del servidor");
}
