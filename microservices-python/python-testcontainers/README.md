# Python Testcontainers

FastAPI service with containerized integration tests using testcontainers-python.

## Quick Start

```bash
pip install -r requirements.txt
uvicorn main:app --host 0.0.0.0 --port 8093
pytest tests/ -v
```

## Tech Stack

- **HTTP:** FastAPI + uvicorn
- **Testing:** pytest + testcontainers-python
- **Database:** SQLite (in-memory for dev), PostgreSQL (in testcontainers for tests)

## What You'll Learn

- testcontainers-python for spinning up real databases in tests
- Integration testing with real dependencies
- Pytest fixtures for test lifecycle management
- Session-scoped containers for performance

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/products/` | Create a product |
| GET | `/products/{id}` | Get product by ID |
| PUT | `/products/{id}` | Update a product |
| DELETE | `/products/{id}` | Delete a product |

## Demo

```bash
curl -X POST http://localhost:8093/products/ -H "Content-Type: application/json" -d '{"name":"Widget","price":29.99,"stock":100}'
curl http://localhost:8093/products/<product-id>
curl -X PUT http://localhost:8093/products/<product-id> -H "Content-Type: application/json" -d '{"price":24.99}'
curl -X DELETE http://localhost:8093/products/<product-id>
```

## Project Structure

```
python-testcontainers/
├── main.py                # FastAPI entry point
├── product_service.py     # Product business logic
├── product_handler.py     # Product API routes
├── models.py              # Pydantic models
├── repository.py          # SQLite data access layer
├── tests/
│   └── test_product.py    # Containerized integration tests
├── requirements.txt
├── test.http
└── README.md
```
