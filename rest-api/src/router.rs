use axum::routing::{delete, post, put};
use tower_http::trace::TraceLayer;

pub async fn create_router(dbpool: sqlx::Pool<sqlx::Sqlite>) -> axum::Router {
    use crate::api::{ping, todo_create, todo_delete, todo_list, todo_read, todo_update};

    use axum::{Router, routing::get};
    use tower_http::cors::{Any, CorsLayer};

    let todo_routes = Router::new()
        .route("/todos", get(todo_list))
        .route("/todos/{id}", get(todo_read))
        .route("/todos", post(todo_create))
        .route("/todos/{id}", put(todo_update))
        .route("/todos/{id}", delete(todo_delete));

    Router::new()
        .route("/alive", get(|| async { "ok" }))
        .route("/ready", get(ping))
        .nest(
            // [.nest] allow u 2 break app into smaller pieces and compose them together
            "/v1",
            todo_routes,
        )
        .with_state(dbpool)
        .layer(CorsLayer::new().allow_methods(Any).allow_origin(Any))
        .layer(TraceLayer::new_for_http())
}
