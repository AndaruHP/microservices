# go-graphql

GraphQL API built with Go, Gin, and gqlgen.

## Quick Start

```bash
go mod tidy
go generate ./...
go run .
```

Server runs on `http://localhost:8084/graphql`.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP | Gin |
| GraphQL | 99designs/gqlgen |
| Logging | slog |

## What You'll Learn

- Schema-first GraphQL with gqlgen
- Query and mutation resolvers
- DataLoader pattern to solve N+1
- In-memory data with mutex safety

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/graphql` | GraphQL endpoint (queries + mutations) |

## Demo

```bash
# Query all books
curl -X POST http://localhost:8084/graphql \
  -H "Content-Type: application/json" \
  -d '{"query":"{ books { id title isbn author { name } } }"}'

# Create a book
curl -X POST http://localhost:8084/graphql \
  -H "Content-Type: application/json" \
  -d '{"query":"mutation { createBook(title: \"Dune\", isbn: \"978-0441172719\", authorId: \"1\") { id title } }"}'
```

## Project Structure

```
go-graphql/
├── main.go            # Gin server entry
├── gqlgen.yml         # gqlgen config
├── schema.graphqls    # GraphQL schema
├── resolver.go        # Query/mutation resolvers
├── models/models.go   # Go model types
├── graphql/generated.go  # Generated GraphQL code
├── test.http          # HTTP test file
└── README.md
```
