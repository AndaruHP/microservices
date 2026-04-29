use crate::models::Product;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct Repository {
    products: Arc<Mutex<HashMap<String, Product>>>,
}

impl Repository {
    pub fn new() -> Self {
        Self {
            products: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn create(&self, product: Product) -> Result<Product> {
        let mut products = self.products.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        let id = product.id.clone();
        products.insert(id.clone(), product.clone());
        tracing::info!("Product created: {}", id);
        Ok(product)
    }

    pub fn get(&self, id: &str) -> Result<Option<Product>> {
        let products = self.products.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        Ok(products.get(id).cloned())
    }

    pub fn update(&self, id: &str, updates: crate::models::UpdateProductRequest) -> Result<Option<Product>> {
        let mut products = self.products.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        if let Some(product) = products.get_mut(id) {
            if let Some(name) = updates.name {
                product.name = name;
            }
            if let Some(price) = updates.price {
                product.price = price;
            }
            if let Some(stock) = updates.stock {
                product.stock = stock;
            }
            let updated = product.clone();
            tracing::info!("Product updated: {}", id);
            Ok(Some(updated))
        } else {
            Ok(None)
        }
    }

    pub fn delete(&self, id: &str) -> Result<bool> {
        let mut products = self.products.lock().map_err(|e| anyhow::anyhow!(e.to_string()))?;
        let removed = products.remove(id).is_some();
        if removed {
            tracing::info!("Product deleted: {}", id);
        }
        Ok(removed)
    }
}
