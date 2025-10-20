use crate::router::create_router;

pub mod todo;
pub mod error;
pub mod router;
mod api;

#[tokio::main]
async fn main() {
    init_tracing(); // init the tracing & logging 4 our service & its deps

    let dbpool = init_dbpool().await
        .expect("Couldnt init DB pool"); // init the DB pool
    
    let router = create_router(dbpool).await; // creates the core appl service & its routes
    
    let bind_addr = std::env::var("BIND_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_string()); // fetch the binding addr from env var BIND_ADDR or defaultvalue 
    let listener = tokio::net::TcpListener::bind(bind_addr).await.unwrap();

    axum::serve(listener, router.into_make_service())
        .await
        .expect("unable to start server");
}

fn init_tracing() {
    use tracing_subscriber::{
        filter::LevelFilter, fmt, prelude::*, EnvFilter
    };

    let rust_log = std::env::var(EnvFilter::DEFAULT_ENV)
        .unwrap_or_else(|_| "sqlx=info,tower_http=debug,info".to_string());

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(
            EnvFilter::builder()
                    .with_default_directive(LevelFilter::INFO.into())
                    .parse_lossy(rust_log)   
        )
        .init();
}

async fn init_dbpool() -> Result<sqlx::Pool<sqlx::Sqlite>, sqlx::Error>{
    use sqlx::sqlite::{SqliteConnectOptions,SqlitePoolOptions};
    use std::str::FromStr;
    
    let db_connection_str = std::env::var("DATABASE_URL")
    .unwrap_or_else(|_| "sqlite::db.sqlite".to_string());

    let dbpool = SqlitePoolOptions::new()
        .connect_with(SqliteConnectOptions::from_str(&db_connection_str)?
        .create_if_missing(true))
        .await
        .expect("can't connect to db");

    sqlx::migrate!("./migrations")
        .run(&dbpool)
        .await
        .expect("db migration failed!");
    
    Ok(dbpool)
}
