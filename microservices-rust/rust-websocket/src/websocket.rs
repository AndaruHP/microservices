use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::response::IntoResponse;
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{mpsc, RwLock};
use tracing::info;

use crate::models::ChatMessage;
use crate::room::RoomStore;

type Tx = mpsc::UnboundedSender<String>;
type RoomClients = Arc<RwLock<HashMap<String, HashMap<String, Tx>>>>;

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    axum::extract::State(state): axum::extract::State<crate::AppState>,
) -> impl IntoResponse {
    ws.on_upgrade(move |socket| {
        handle_socket(socket, state.rooms.clone(), state.room_clients.clone())
    })
}

async fn handle_socket(
    socket: WebSocket,
    _rooms: RoomStore,
    room_clients: RoomClients,
) {
    let (mut tx, mut rx) = socket.split();
    let (user_tx, mut user_rx) = mpsc::unbounded_channel::<String>();
    let mut user_id: Option<String> = None;
    let mut room_name: Option<String> = None;

    let forward = tokio::spawn(async move {
        while let Some(msg) = user_rx.recv().await {
            if tx.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    while let Some(Ok(msg)) = rx.next().await {
        if let Message::Text(text) = msg {
            if user_id.is_none() {
                user_id = Some(text.clone());
                info!("New user connected: {}", text);
                let _ = user_tx.send("Connected. Join a room with: JOIN <room>".into());
                continue;
            }

            if room_name.is_none() && text.starts_with("JOIN ") {
                let parts: Vec<&str> = text.splitn(2, ' ').collect();
                if parts.len() == 2 {
                    let room = parts[1].to_string();
                    let uid = user_id.clone().unwrap();
                    let mut clients = room_clients.write().await;
                    clients
                        .entry(room.clone())
                        .or_default()
                        .insert(uid.clone(), user_tx.clone());
                    drop(clients);
                    room_name = Some(room.clone());
                    let _ = user_tx.send(format!("Joined room: {}", room));
                    broadcast_join(&room_clients, &room, &uid).await;
                }
                continue;
            }

            if let (Some(ref uid), Some(ref room)) = (&user_id, &room_name) {
                let chat = ChatMessage {
                    room: room.clone(),
                    user: uid.clone(),
                    content: text.clone(),
                };
                if let Ok(json) = serde_json::to_string(&chat) {
                    broadcast_message(&room_clients, room, &json, Some(uid)).await;
                }
            }
        }
    }

    forward.abort();

    if let (Some(ref uid), Some(ref room)) = (&user_id, &room_name) {
        let mut clients = room_clients.write().await;
        if let Some(room_map) = clients.get_mut(room) {
            room_map.remove(uid);
        }
    }
}

async fn broadcast_join(room_clients: &RoomClients, room: &str, user_id: &str) {
    let clients = room_clients.read().await;
    if let Some(room_clients_map) = clients.get(room) {
        let msg = format!("{} joined the room", user_id);
        for (uid, tx) in room_clients_map {
            if uid != user_id {
                let _ = tx.send(msg.clone());
            }
        }
    }
}

async fn broadcast_message(
    room_clients: &RoomClients,
    room: &str,
    message: &str,
    exclude: Option<&str>,
) {
    let clients = room_clients.read().await;
    if let Some(room_clients_map) = clients.get(room) {
        for (uid, tx) in room_clients_map {
            if exclude.map_or(true, |e| e != uid) {
                let _ = tx.send(message.to_string());
            }
        }
    }
}
