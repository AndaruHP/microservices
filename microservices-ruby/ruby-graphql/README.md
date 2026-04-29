# ruby-graphql

GraphQL API built with Sinatra and graphql-ruby.

## Quick Start

```bash
cd ruby-graphql
bundle install
ruby app.rb
```

## Tech Stack

- **HTTP**: Sinatra
- **GraphQL**: graphql-ruby
- **Server**: Puma

## What You'll Learn

- GraphQL schema design with types, queries, and mutations
- DataLoader pattern for N+1 query prevention
- Error handling in GraphQL resolvers
- In-memory data store patterns

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Health check |
| POST | `/graphql` | GraphQL endpoint |

### Queries

- `books` — list all books
- `book(id: ID!)` — get single book
- `authors` — list all authors

### Mutations

- `createBook(title, isbn, authorId)` — create a book
- `deleteBook(id: ID!)` — delete a book

## Demo

```bash
curl -X POST http://localhost:8084/graphql \
  -H "Content-Type: application/json" \
  -d '{"query": "{ books { id title author { name } } }"}'
```

## Project Structure

```
ruby-graphql/
├── Gemfile
├── config.ru
├── app.rb          # Sinatra entry point
├── schema.rb       # GraphQL schema definition
├── types/
│   ├── query_type.rb
│   ├── mutation_type.rb
│   ├── book_type.rb
│   └── author_type.rb
├── resolvers.rb    # Data resolvers & store
├── test.http
└── README.md
```
