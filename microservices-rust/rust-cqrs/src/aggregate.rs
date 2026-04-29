use crate::models::{Product, ProductEvent};
use chrono::Utc;

pub struct ProductAggregate {
    pub product: Option<Product>,
}

impl ProductAggregate {
    pub fn new() -> Self {
        Self { product: None }
    }

    pub fn load(&mut self, events: &[ProductEvent]) {
        self.product = None;
        for event in events {
            self.apply(event);
        }
    }

    pub fn apply(&mut self, event: &ProductEvent) {
        match event {
            ProductEvent::ProductCreated {
                product_id,
                name,
                price,
                quantity,
                ..
            } => {
                self.product = Some(Product {
                    id: product_id.clone(),
                    name: name.clone(),
                    price: *price,
                    quantity: *quantity,
                });
            }
            ProductEvent::ProductUpdated {
                name,
                price,
                quantity,
                ..
            } => {
                if let Some(ref mut p) = self.product {
                    if let Some(n) = name {
                        p.name = n.clone();
                    }
                    if let Some(pr) = price {
                        p.price = *pr;
                    }
                    if let Some(q) = quantity {
                        p.quantity = *q;
                    }
                }
            }
            ProductEvent::ProductDeleted { .. } => {
                self.product = None;
            }
        }
    }

    pub fn create(&mut self, product_id: String, name: String, price: f64, quantity: i32) -> ProductEvent {
        let event = ProductEvent::ProductCreated {
            product_id: product_id.clone(),
            name: name.clone(),
            price,
            quantity,
            timestamp: Utc::now(),
        };
        self.apply(&event);
        event
    }

    pub fn update(&mut self, product_id: &str, name: Option<String>, price: Option<f64>, quantity: Option<i32>) -> Option<ProductEvent> {
        if self.product.is_none() {
            return None;
        }
        let event = ProductEvent::ProductUpdated {
            product_id: product_id.to_string(),
            name,
            price,
            quantity,
            timestamp: Utc::now(),
        };
        self.apply(&event);
        Some(event)
    }

    pub fn delete(&mut self, product_id: &str) -> Option<ProductEvent> {
        if self.product.is_none() {
            return None;
        }
        let event = ProductEvent::ProductDeleted {
            product_id: product_id.to_string(),
            timestamp: Utc::now(),
        };
        self.apply(&event);
        Some(event)
    }

    pub fn get_product(&self) -> Option<&Product> {
        self.product.as_ref()
    }
}
