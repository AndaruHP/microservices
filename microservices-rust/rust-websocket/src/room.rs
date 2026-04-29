use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

type Sender = tokio::sync::mpsc::UnboundedSender<String>;

pub struct Room {
    pub name: String,
    pub clients: HashMap<String, Sender>,
}

impl Room {
    pub fn new(name: String) -> Self {
        Self {
            name,
            clients: HashMap::new(),
        }
    }

    pub fn add_client(&mut self, user_id: String, sender: Sender) {
        info!("User {} joined room {}", user_id, self.name);
        self.clients.insert(user_id, sender);
    }

    pub fn remove_client(&mut self, user_id: &str) {
        info!("User {} left room {}", user_id, self.name);
        self.clients.remove(user_id);
    }

    pub fn broadcast(&self, message: &str, exclude: Option<&str>) {
        for (user_id, sender) in &self.clients {
            if exclude.map_or(true, |e| e != user_id) {
                let _ = sender.send(message.to_string());
            }
        }
    }
}

pub type RoomStore = Arc<RwLock<HashMap<String, Room>>>;

pub async fn create_room(store: &RoomStore, name: String) -> Result<(), String> {
    let mut rooms = store.write().await;
    if rooms.contains_key(&name) {
        return Err(format!("Room '{}' already exists", name));
    }
    rooms.insert(name.clone(), Room::new(name));
    Ok(())
}

pub async fn delete_room(store: &RoomStore, name: &str) -> Result<(), String> {
    let mut rooms = store.write().await;
    if rooms.remove(name).is_none() {
        return Err(format!("Room '{}' not found", name));
    }
    Ok(())
}

pub async fn list_rooms(store: &RoomStore) -> Vec<String> {
    let rooms = store.read().await;
    rooms.keys().cloned().collect()
}
