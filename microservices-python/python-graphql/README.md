# Python GraphQL Service

FastAPI + Strawberry GraphQL microservice with DataLoader for efficient batched queries.

## Quick Start

```bash
cd python-graphql
pip install -r requirements.txt
uvicorn main:app --port 8084
```

## Tech Stack

- **FastAPI** — Async HTTP framework
- **Strawberry GraphQL** — Type-safe GraphQL schema
- **DataLoader** — Batched N+1 query prevention
- **uvicorn** — ASGI server

## What You'll Learn

- GraphQL schema design with Strawberry
- Query and mutation resolvers
- DataLoader pattern for N+1 prevention
- GraphQL input types and type safety

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/graphql` | GraphQL endpoint |
| GET | `/health` | Health check |

### GraphQL Queries

```graphql
{ books { id title authorName price } }
{ book(id: "1") { id title price } }
{ authors { id name country } }
{ booksByAuthor(authorId: 1) { id title } }
```

### GraphQL Mutations

```graphql
mutation { createBook(input: { title: "New", authorId: 1, authorName: "Author", price: 9.99 }) { id } }
mutation { deleteBook(id: "1") }
```

## Demo

```bash
curl -X POST http://localhost:8084/graphql \
  -H "Content-Type: application/json" \
  -d '{"query": "{ books { id title price } }"}'
```

## Project Structure

```
python-graphql/
├── main.py          # FastAPI entry + GraphQL router
├── schema.py        # Strawberry schema (types, queries, mutations)
├── resolvers.py     # Resolver functions
├── models.py        # Pydantic models + in-memory DB
├── requirements.txt
├── test.http
└── README.md
```
