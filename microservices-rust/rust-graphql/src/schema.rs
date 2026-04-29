use async_graphql::{Context, InputObject, Object, Schema, SimpleObject};
use dashmap::DashMap;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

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

#[derive(InputObject, Deserialize, Debug)]
pub struct CreateBookInput {
    pub title: String,
    pub isbn: String,
    pub author_id: i32,
    pub price: f64,
}

pub struct AppData {
    pub books: DashMap<i32, Book>,
    pub authors: DashMap<i32, Author>,
    pub next_book_id: std::sync::atomic::AtomicI32,
}

impl AppData {
    pub fn new() -> Self {
        let books = DashMap::new();
        let authors = DashMap::new();

        books.insert(1, Book { id: 1, title: "The Rust Programming Language".into(), isbn: "978-1-7185-0044-0".into(), author_id: 1, price: 39.99 });
        books.insert(2, Book { id: 2, title: "Programming Rust".into(), isbn: "978-1-4920-5259-9".into(), author_id: 2, price: 44.99 });
        books.insert(3, Book { id: 3, title: "Rust in Action".into(), isbn: "978-1-6172-9530-3".into(), author_id: 1, price: 34.99 });

        authors.insert(1, Author { id: 1, name: "Carol Nichols".into(), bio: "Rust core team member".into() });
        authors.insert(2, Author { id: 2, name: "Jim Blandy".into(), bio: "Systems programming expert".into() });

        AppData {
            books,
            authors,
            next_book_id: std::sync::atomic::AtomicI32::new(4),
        }
    }
}

#[derive(Default)]
pub struct Query;

#[Object]
impl Query {
    async fn books(&self, ctx: &Context<'_>) -> Vec<Book> {
        let data = ctx.data_unchecked::<Arc<AppData>>();
        data.books.iter().map(|b| b.value().clone()).collect()
    }

    async fn book(&self, ctx: &Context<'_>, id: i32) -> Option<Book> {
        let data = ctx.data_unchecked::<Arc<AppData>>();
        data.books.get(&id).map(|b| b.value().clone())
    }

    async fn authors(&self, ctx: &Context<'_>) -> Vec<Author> {
        let data = ctx.data_unchecked::<Arc<AppData>>();
        data.authors.iter().map(|a| a.value().clone()).collect()
    }

    async fn author(&self, ctx: &Context<'_>, id: i32) -> Option<Author> {
        let data = ctx.data_unchecked::<Arc<AppData>>();
        data.authors.get(&id).map(|a| a.value().clone())
    }
}

#[derive(Default)]
pub struct Mutation;

#[Object]
impl Mutation {
    async fn create_book(&self, ctx: &Context<'_>, input: CreateBookInput) -> Book {
        let data = ctx.data_unchecked::<Arc<AppData>>();
        let id = data.next_book_id.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let book = Book {
            id,
            title: input.title,
            isbn: input.isbn,
            author_id: input.author_id,
            price: input.price,
        };
        data.books.insert(id, book.clone());
        tracing::info!(book_id = id, "Book created");
        book
    }

    async fn delete_book(&self, ctx: &Context<'_>, id: i32) -> bool {
        let data = ctx.data_unchecked::<Arc<AppData>>();
        let removed = data.books.remove(&id).is_some();
        if removed {
            tracing::info!(book_id = id, "Book deleted");
        }
        removed
    }
}

pub type AppSchema = Schema<Query, Mutation, async_graphql::EmptySubscription>;

pub fn create_schema() -> AppSchema {
    let data = Arc::new(AppData::new());
    AppSchema::build(Query::default(), Mutation::default(), async_graphql::EmptySubscription)
        .data(data)
        .finish()
}
