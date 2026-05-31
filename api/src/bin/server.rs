// QRSDK API Server — standalone binary
#[tokio::main]
async fn main() {
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(8080);

    println!("QRSDK v{} — REST API Server", env!("CARGO_PKG_VERSION"));
    qrsdk_api::server::start(port).await;
}
