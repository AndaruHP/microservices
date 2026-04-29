mod handlers;
mod models;
mod room;
mod websocket;

use axum::routing::{delete, get, post};
use axum::Router;
use room::RoomStore;
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};

#[derive(Clone)]
pub struct AppState {
    rooms: RoomStore,
    room_clients: Arc<RwLock<HashMap<String, HashMap<String, mpsc::UnboundedSender<String>>>>>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "rust_websocket=info".into()),
        )
        .init();

    let state = AppState {
        rooms: Arc::new(RwLock::new(HashMap::new())),
        room_clients: Arc::new(RwLock::new(HashMap::new())),
    };

    let app = Router::new()
        .route("/rooms", post(handlers::create_room_handler))
        .route("/rooms", get(handlers::list_rooms_handler))
        .route("/rooms/{name}", delete(handlers::delete_room_handler))
        .route("/ws", get(websocket::ws_handler))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8082")
        .await
        .expect("Failed to bind port 8082");

    tracing::info!("Server running on http://0.0.0.0:8082");
    axum::serve(listener, app)
        .await
        .expect("Server failed");
}

#[cfg(test)]
mod tests {
    use crate::models::ChatMessage;
    use crate::room::{create_room, delete_room, list_rooms, RoomStore};
    use std::collections::HashMap;
    use std::sync::Arc;
    use tokio::sync::RwLock;

    #[test]
    fn test_chat_message_serialization() {
        let msg = ChatMessage {
            room: "general".to_string(),
            user: "alice".to_string(),
            content: "hello".to_string(),
        };
        let json = serde_json::to_string(&msg).unwrap();
        assert!(json.contains("alice"));
    }

    #[tokio::test]
    async fn test_room_creation() {
        let store: RoomStore = Arc::new(RwLock::new(HashMap::new()));
        create_room(&store, "test".to_string()).await.unwrap();
        let rooms = list_rooms(&store).await;
        assert_eq!(rooms.len(), 1);
    }

    #[tokio::test]
    async fn test_room_deletion() {
        let store: RoomStore = Arc::new(RwLock::new(HashMap::new()));
        create_room(&store, "test".to_string()).await.unwrap();
        delete_room(&store, "test").await.unwrap();
        let rooms = list_rooms(&store).await;
        assert_eq!(rooms.len(), 0);
    }
}
