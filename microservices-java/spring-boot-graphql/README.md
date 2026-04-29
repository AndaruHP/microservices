# Spring Boot GraphQL

A Spring Boot project demonstrating GraphQL patterns including schema-first design, queries, mutations, subscriptions via WebSocket, and DataLoader for solving the N+1 problem.

## Quick Start

1. Run the application:
   ```bash
   mvn spring-boot:run
   ```

2. Open `test.http` in your IDE (IntelliJ or VS Code with REST Client) and run the requests, or open the GraphiQL IDE in your browser at:
   ```
   http://localhost:8084/graphiql
   ```

## Tech Stack

- Java 21
- Spring Boot 3.3.0
- Spring GraphQL
- GraphQL

## What You'll Learn

- Schema-first design — Define your API contract in `schema.graphqls` before writing resolvers
- Queries — Fetch data with flexible field selection
- Mutations — Modify data (create, delete)
- Subscriptions — Real-time updates via reactive streams (WebSocket)
- DataLoader / BatchMapping — Solve the N+1 query problem with batch loading

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/graphql` | GraphQL endpoint (all operations) |
| GET | `/graphiql` | GraphiQL interactive IDE |

## Demo

### Query — Get all books

```graphql
POST http://localhost:8084/graphql
Content-Type: application/json

{
  "query": "{ books { id title author year price } }"
}
```

### Mutation — Create a book

```graphql
POST http://localhost:8084/graphql
Content-Type: application/json

{
  "query": "mutation CreateBook($title: String!, $author: String!, $year: Int!, $price: Double!) { createBook(title: $title, author: $author, year: $year, price: $price) { id title author year price } }",
  "variables": {
    "title": "Clean Architecture",
    "author": "Robert C. Martin",
    "year": 2017,
    "price": 39.99
  }
}
```

### Mutation — Delete a book

```graphql
POST http://localhost:8084/graphql
Content-Type: application/json

{
  "query": "mutation DeleteBook($id: ID!) { deleteBook(id: $id) }",
  "variables": { "id": "1" }
}
```

## Project Structure

```
spring-boot-graphql/
├── pom.xml
├── test.http
└── src/main/java/com/example/graphql/
    ├── GraphqlApplication.java
    ├── model/
    │   ├── Author.java          # Record: id, name
    │   └── Book.java            # Record: id, title, isbn, authorId
    ├── repository/
    │   ├── AuthorRepository.java  # In-memory, pre-seeded with 3 authors
    │   └── BookRepository.java    # In-memory with CRUD operations
    ├── controller/
    │   ├── BookQueryController.java      # @QueryMapping + @SchemaMapping
    │   ├── BookMutationController.java   # @MutationMapping
    │   └── BookSubscriptionController.java # @SubscriptionMapping (reactive)
    └── dataloader/
        └── AuthorDataLoader.java   # @BatchMapping for N+1 solution
```
