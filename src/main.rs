use std::net::SocketAddr;

use letrasync::app;

#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);

    // Solo escucha en localhost: sin cuentas y sin internet.
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .unwrap_or_else(|e| panic!("No se pudo abrir http://{addr}: {e}"));

    println!("LetraSync v2 listo en http://{addr}");
    println!("Pulsa Ctrl+C para parar.");

    axum::serve(listener, app())
        .await
        .expect("Error del servidor");
}
