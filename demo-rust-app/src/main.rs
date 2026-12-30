use actix_web::{web, App, HttpServer, HttpResponse};
use actix_web_prom::PrometheusMetricsBuilder;
use tracing::{info, warn, Level};
use tracing_subscriber::FmtSubscriber;

use prometheus::IntCounter;
use std::sync::LazyLock;

static REQUESTS: LazyLock<IntCounter> =
    LazyLock::new(|| {
        IntCounter::new(
            "rust_app_requests_total",
            "Total number of homepage requests",
        )
        .unwrap()
    });

async fn home() -> &'static str {
    REQUESTS.inc();

    "Hello from Rust! Monitoring is working."
}

async fn health() -> HttpResponse {

    //implementing a file-based health check
    //return 500 if a certain file exists

    if std::path::Path::new("error.txt").exists() || std::path::Path::new("fail.txt").exists() {
        return HttpResponse::InternalServerError().finish();
    }

    HttpResponse::Ok().body("Your Health is good dear Mr. Mal Ignant")

}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    //initializing login
    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("Unable to set the global default.");

    info!("Starting the rust app");
    warn!("here is a warning");

    let prometheus = PrometheusMetricsBuilder::new("rust_app")
        .endpoint("/metrics")
        .build()
        .unwrap();

    prometheus
        .registry
        .register(Box::new(REQUESTS.clone()))
        .unwrap();

    println!("Rust application running on port 8080");

    HttpServer::new(move || {
        App::new()
            .wrap(prometheus.clone())
            .route("/", web::get().to(home))
            .route("/health", web::get().to(health))
    })
    .bind(("0.0.0.0", 8080))?
    .run()
    .await
}
