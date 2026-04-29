use shared::InventoryItem;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct InventoryRepository {
    items: Arc<Mutex<HashMap<String, InventoryItem>>>,
}

impl InventoryRepository {
    pub fn new() -> Self {
        Self {
            items: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn create(&self, item: InventoryItem) -> Result<InventoryItem> {
        let mut items = self.items.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        let id = item.id.clone();
        items.insert(id.clone(), item.clone());
        tracing::info!("Inventory item created: {}", id);
        Ok(item)
    }

    pub fn get(&self, id: &str) -> Result<Option<InventoryItem>> {
        let items = self.items.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        Ok(items.get(id).cloned())
    }

    pub fn reduce_stock(&self, id: &str, quantity: u32) -> Result<bool> {
        let mut items = self.items.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        if let Some(item) = items.get_mut(id) {
            if item.stock >= quantity {
                item.stock -= quantity;
                tracing::info!("Stock reduced for {}: -{}", id, quantity);
                Ok(true)
            } else {
                Ok(false)
            }
        } else {
            Ok(false)
        }
    }
}
