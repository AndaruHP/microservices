# Python CQRS Microservice

## Quick Start

```bash
pip install -r requirements.txt
uvicorn main:app --port 8087
```

## Tech Stack

- **FastAPI** — Async HTTP framework
- **Pydantic** — Data validation
- **Manual CQRS** — Command/Query Separation pattern
- **Event Sourcing** — In-memory event store

## What You'll Learn

- Command and Query Responsibility Segregation (CQRS)
- Event sourcing with append-only event stores
- Aggregate roots and domain events
- Separating read and write models

## API Endpoints

| Method   | Endpoint              | Description         |
|----------|-----------------------|---------------------|
| POST     | /products             | Create a product    |
| PUT      | /products/{id}        | Update a product    |
| DELETE   | /products/{id}        | Delete a product    |
| GET      | /products/{id}        | Get a product       |
| GET      | /products             | List all products   |

## Demo

```bash
# Create
curl -X POST http://localhost:8087/products \
  -H "Content-Type: application/json" \
  -d '{"name":"Laptop","price":999.99,"quantity":50}'

# List
curl http://localhost:8087/products
```

## Project Structure

```
python-cqrs/
├── main.py            # FastAPI entry point
├── command_handler.py # Write-side commands
├── query_handler.py   # Read-side queries
├── aggregate.py       # Domain aggregate root
├── event_store.py     # In-memory event store
├── models.py          # Pydantic models
├── requirements.txt
├── test.http
└── README.md
```
