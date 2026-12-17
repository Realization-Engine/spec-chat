use std::net::SocketAddr;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let db = PathBuf::from(std::env::var("PIZZASHOP_DB").unwrap_or_else(|_| "pizzashop.db".into()));
    let addr: SocketAddr = std::env::var("PIZZASHOP_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:5100".into())
        .parse()
        .expect("PIZZASHOP_ADDR must be host:port");
    if let Err(error) = pizzashop_infrastructure::Store::create(&db) {
        eprintln!("Cannot open {}: {error}", db.display());
        std::process::exit(1);
    }
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    println!("PizzaShop API on http://{addr} using {}", db.display());
    axum::serve(listener, pizzashop_api::app(db)).await.expect("server");
}
