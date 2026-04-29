use async_graphql::SimpleObject;
use serde::{Deserialize, Serialize};

#[derive(SimpleObject, Serialize, Deserialize, Clone, Debug)]
pub struct Book {
    pub id: i32,
    pub title: String,
    pub isbn: String,
    pub author_id: i32,
    pub price: f64,
}

#[derive(SimpleObject, Serialize, Deserialize, Clone, Debug)]
pub struct Author {
    pub id: i32,
    pub name: String,
    pub bio: String,
}

#[derive(Deserialize, Debug)]
pub struct CreateBookInput {
    pub title: String,
    pub isbn: String,
    pub author_id: i32,
    pub price: f64,
}
