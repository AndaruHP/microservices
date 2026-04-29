use tokio::sync::broadcast;
use tracing::info;

use crate::models::Event;

#[derive(Clone)]
pub struct EventService {
    sender: broadcast::Sender<Event>,
}

impl EventService {
    pub fn new(buffer_size: usize) -> Self {
        let (sender, _) = broadcast::channel(buffer_size);
        EventService { sender }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.sender.subscribe()
    }

    pub async fn publish(&self, event: Event) {
        info!(event_id = %event.id, event_type = %event.event_type, "Publishing event");
        let _ = self.sender.send(event);
    }

    pub fn subscriber_count(&self) -> usize {
        self.sender.receiver_count()
    }
}
