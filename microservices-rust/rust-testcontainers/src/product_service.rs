use crate::models::{Product, UpdateProductRequest};
use crate::repository::Repository;
use anyhow::Result;

#[derive(Clone)]
pub struct ProductService {
    repository: Repository,
}

impl ProductService {
    pub fn new() -> Self {
        Self {
            repository: Repository::new(),
        }
    }

    pub fn create_product(&self, name: String, price: f64, stock: u32) -> Result<Product> {
        let product = Product::new(name, price, stock);
        self.repository.create(product)
    }

    pub fn get_product(&self, id: &str) -> Result<Option<Product>> {
        self.repository.get(id)
    }

    pub fn update_product(&self, id: &str, updates: UpdateProductRequest) -> Result<Option<Product>> {
        self.repository.update(id, updates)
    }

    pub fn delete_product(&self, id: &str) -> Result<bool> {
        self.repository.delete(id)
    }
}
