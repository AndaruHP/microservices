# Ruby Testcontainers

Containerized integration tests for a Sinatra microservice using Testcontainers.

## Quick Start

```bash
bundle install
bundle exec ruby app.rb
```

Run tests:

```bash
bundle exec rspec spec/product_spec.rb
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Sinatra |
| Testing | RSpec |
| Test Containers | testcontainers-ruby |
| HTTP Testing | rack-test |

## What You'll Learn

- Testcontainers for Ruby integration testing
- Containerized PostgreSQL for tests
- Full CRUD API with real database backing
- RSpec request specs with Rack::Test
- Wait strategies for container readiness
- Test lifecycle management

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | `/products` | Create a product |
| GET | `/products/:id` | Get product by ID |
| PUT | `/products/:id` | Update a product |
| DELETE | `/products/:id` | Delete a product |
| GET | `/products` | List all products |

## Demo

```bash
# Start the app
bundle exec ruby app.rb

# In another terminal, run tests
bundle exec rspec spec/product_spec.rb

# Or use test.http to manually test endpoints
```

## Project Structure

```
ruby-testcontainers/
├── Gemfile
├── config.ru
├── app.rb              # Sinatra application
├── product_service.rb  # Business logic
├── product_handler.rb  # Route handlers
├── models.rb           # Product model
├── repository.rb       # In-memory data store
├── spec/
│   └── product_spec.rb # Integration tests with Testcontainers
├── test.http
└── README.md
```
