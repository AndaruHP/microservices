# rust-graphql

GraphQL API built with Axum and async-graphql featuring DataLoader for efficient data fetching.

## Quick Start

```bash
cargo run
```

Server starts on `http://localhost:8084`. GraphQL Playground at `/graphql/playground`.

## Tech Stack

| Component    | Library           |
|--------------|-------------------|
| HTTP Server  | Axum 0.7          |
| GraphQL      | async-graphql 7.0 |
| Async Runtime| Tokio             |
| Serialization| serde + serde_json|

## What You'll Learn

- Schema definition with `async-graphql` macros
- Query and Mutation resolvers
- DataLoader pattern for N+1 problem
- In-memory data store with `dashmap`

## API Endpoints

| Method | Endpoint           | Description         |
|--------|--------------------|---------------------|
| POST   | /graphql           | GraphQL endpoint    |
| GET    | /graphql/playground| GraphQL Playground  |

## Queries

- `books` - List all books
- `book(id: Int)` - Get book by ID
- `authors` - List all authors
- `author(id: Int)` - Get author by ID

## Mutations

- `createBook(input: CreateBookInput!)` - Create a new book
- `deleteBook(id: Int!)` - Delete a book by ID

## Demo

```bash
# Start server
cargo run

# Query all books
curl -X POST http://localhost:8084/graphql \
  -H "Content-Type: application/json" \
  -d '{"query":"{ books { id title price } }"}'

# Create a book
curl -X POST http://localhost:8084/graphql \
  -H "Content-Type: application/json" \
  -d '{"query":"mutation { createBook(input: { title: \"Rust Patterns\", isbn: \"123\", authorId: 1, price: 29.99 }) { id title } }"}'
```

## Project Structure

```
rust-graphql/
├── Cargo.toml
├── src/
│   ├── main.rs      # Entry point, Axum server
│   ├── schema.rs    # GraphQL schema, Query/Mutation types
│   ├── resolvers.rs # Field resolvers
│   └── models.rs    # Book, Author, CreateBookInput
├── test.http
└── README.md
```
