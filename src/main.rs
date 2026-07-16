mod api;
mod config;
mod limit;
mod store;

use api::routes::AppState;
use config::settings::Settings;
use limit::rate_limiter::RateLimiter;
use std::io::Write;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use store::db::Db;

#[tokio::main]
async fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format(|buf, record| {
            let ts = buf.timestamp();
            writeln!(
                buf,
                "[{} {} {}] {}",
                ts,
                record.level(),
                record.target(),
                record.args(),
            )
        })
        .init();

    let settings = load_settings();
    let db = Db::open(Path::new(&settings.storage.db_path)).expect("Failed to open database");
    let limiter = RateLimiter::new(
        settings.rate_limit.max_posts,
        Duration::from_secs(settings.rate_limit.window_secs),
    );

    let bind: SocketAddr = settings
        .server
        .bind
        .parse()
        .expect("Invalid bind address in config");
    let state = AppState {
        settings: Arc::new(settings),
        db: Arc::new(db),
        limiter: Arc::new(limiter),
    };
    let app = api::routes::router(state);

    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .expect("Failed to bind listener");
    log::info!("listening on {}", bind);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await
    .expect("Failed to run server");
}

fn load_settings() -> Settings {
    let path = std::env::args()
        .nth(1)
        .or_else(|| std::env::var("MINREACTIONS_CONFIG").ok())
        .map(PathBuf::from);
    match path {
        Some(path) => {
            let settings = Settings::load(&path).expect("Failed to load config");
            log::info!("loaded config from {}", path.display());
            settings
        }
        None => {
            log::info!("no config given, using defaults");
            Settings::default()
        }
    }
}

async fn shutdown_signal() {
    tokio::signal::ctrl_c()
        .await
        .expect("Failed to listen for ctrl-c");
    log::info!("shutting down");
}
