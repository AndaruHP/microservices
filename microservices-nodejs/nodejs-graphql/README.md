# nodejs-graphql

GraphQL microservice with Apollo Server, DataLoader, and in-memory book/author data.

## Quick Start

```bash
npm install
npm start
```

Server runs on **http://localhost:8084/graphql**

## Tech Stack

| Technology | Purpose |
|---|---|
| Express | HTTP server |
| Apollo Server Express | GraphQL server |
| DataLoader | N+1 query prevention |
| Jest + Supertest | Testing |

## What You'll Learn

- GraphQL schema design with types, queries, and mutations
- Resolver patterns with nested field resolution
- DataLoader for batching and caching
- In-memory data modeling

## API Endpoints

| Method | Endpoint | Description |
|---|---|---|
| POST | /graphql | GraphQL endpoint (all operations) |

### GraphQL Operations

| Operation | Name | Description |
|---|---|---|
| Query | books | Get all books |
| Query | book(id) | Get single book by ID |
| Query | authors | Get all authors |
| Mutation | createBook | Create a new book |
| Mutation | deleteBook | Delete a book by ID |

## Demo

```graphql
# Get all books with author info
{
  books {
    title
    isbn
    author {
      name
      bio
    }
  }
}

# Create a book
mutation {
  createBook(title: "New Book", isbn: "978-0000000000", authorId: 1) {
    id
    title
  }
}
```

Run `test.http` with REST Client extension or use the Apollo Playground at http://localhost:8084/graphql

## Project Structure

```
src/
  index.js        # Express + Apollo entry point
  schema.js       # GraphQL type definitions
  resolvers.js    # Query/mutation/field resolvers
  models.js       # In-memory data store
```
