mod models;
mod schema;

use axum::{routing::{post, get}, Json, Router};
use std::net::SocketAddr;
use tracing_subscriber::prelude::*;

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_graphql=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let schema = schema::create_schema();

    let app = Router::new()
        .route("/graphql", post(graphql_handler))
        .route("/graphql/playground", get(graphql_playground))
        .with_state(schema);

    let addr = SocketAddr::from(([0, 0, 0, 0], 8084));
    tracing::info!("GraphQL server listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn graphql_handler(
    axum::extract::State(schema): axum::extract::State<schema::AppSchema>,
    Json(request): Json<async_graphql::Request>,
) -> Json<async_graphql::Response> {
    Json(schema.execute(request).await)
}

async fn graphql_playground() -> axum::response::Html<&'static str> {
    axum::response::Html(r#"<!DOCTYPE html>
<html>
<head><meta charset="utf-8"><title>GraphQL Playground</title>
<link rel="stylesheet" href="https://cdn.jsdelivr.net/npm/graphql-playground-react/build/static/css/index.css" />
<link rel="shortcut icon" href="https://cdn.jsdelivr.net/npm/graphql-playground-react/build/favicon.png" />
<script src="https://cdn.jsdelivr.net/npm/graphql-playground-react/build/static/js/middleware.js"></script>
</head>
<body>
<div id="root" style="height: 100vh;"></div>
<script>window.addEventListener('load', function() {
    GraphQLPlayground.init(document.getElementById('root'), {
        endpoint: '/graphql'
    });
});</script>
</body>
</html>"#)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_schema_creation() {
        let schema = schema::create_schema();
        let result = schema.execute("{ books { id title } }").await;
        assert!(result.is_ok());
        assert!(result.errors.is_empty());
    }

    #[tokio::test]
    async fn test_create_book() {
        let schema = schema::create_schema();
        let result = schema.execute(
            r#"mutation { createBook(input: { title: "Test", isbn: "123", authorId: 1, price: 9.99 }) { id title } }"#
        ).await;
        assert!(result.is_ok());
        assert!(result.errors.is_empty());
    }

    #[tokio::test]
    async fn test_authors_query() {
        let schema = schema::create_schema();
        let result = schema.execute("{ authors { id name } }").await;
        assert!(result.is_ok());
        assert!(result.errors.is_empty());
    }

    #[tokio::test]
    async fn test_delete_book() {
        let schema = schema::create_schema();
        let result = schema.execute("mutation { deleteBook(id: 1) }").await;
        assert!(result.is_ok());
    }
}
