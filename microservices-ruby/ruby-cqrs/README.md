# ruby-cqrs

CQRS (Command Query Responsibility Segregation) with Event Sourcing pattern in Ruby using Sinatra.

## Quick Start

```bash
cd ruby-cqrs
bundle install
ruby app.rb
```

Server runs on http://localhost:8087

## Tech Stack

- **HTTP Framework:** Sinatra
- **Pattern:** CQRS + Event Sourcing
- **Architecture:** Aggregate Root, Command/Query Separation

## What You'll Learn

- Command vs Query separation
- Event sourcing pattern
- Aggregate root implementation
- Event store with append-only log
- Domain-driven design concepts

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /products | Create a product |
| PUT | /products/:id | Update product name or price |
| DELETE | /products/:id | Delete a product |
| GET | /products/:id | Get product by ID |
| GET | /products | List all products |
| GET | /products/:id/history | Get product event history |
| GET | /events | Get all events |

## Demo

```bash
# Create a product
curl -X POST http://localhost:8087/products \
  -H "Content-Type: application/json" \
  -d '{"id":1,"name":"Laptop","price":999.99}'

# Update it
curl -X PUT http://localhost:8087/products/1 \
  -H "Content-Type: application/json" \
  -d '{"price":1299.99}'

# View event history
curl http://localhost:8087/products/1/history

# View all events
curl http://localhost:8087/events
```

## Project Structure

```
ruby-cqrs/
├── Gemfile
├── config.ru
├── app.rb              # Sinatra routes
├── command_handler.rb  # Command side (writes)
├── query_handler.rb    # Query side (reads)
├── aggregate.rb        # Aggregate root
├── event_store.rb      # Event store & Event model
├── models.rb           # Product model
├── test.http
└── README.md
```
