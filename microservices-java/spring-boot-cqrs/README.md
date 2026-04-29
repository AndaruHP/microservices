# Spring Boot CQRS with Axon Framework

A CQRS (Command Query Responsibility Segregation) and Event Sourcing demo using Axon Framework with an in-memory event store. Commands and queries are handled through separate models, with all state changes persisted as domain events.

## Quick Start

1. Start the application:
   ```bash
   mvn spring-boot:run
   ```
2. Open `test.http` in your IDE (IntelliJ IDEA or VS Code with REST Client) and run the requests.

## Tech Stack

- Java 21
- Spring Boot 3.3.0
- Axon Framework 4.9.0
- Maven

## What You'll Learn

- Command/Query separation — commands modify state, queries read through separate models
- Event sourcing — state changes are persisted as events, not direct DB updates
- Aggregate roots — enforce consistency boundaries and publish domain events
- Event handlers — project events into read-optimized view models
- Query handlers — serve read requests against the materialized view

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/products` | Create a new product (command) |
| PUT | `/products/{id}` | Update an existing product (command) |
| DELETE | `/products/{id}` | Delete a product (command) |
| GET | `/products` | Get all products (query) |
| GET | `/products/{id}` | Get a single product by ID (query) |

## Demo

```http
### Create a product
POST http://localhost:8087/products
Content-Type: application/json

{
  "productId": "prod-001",
  "name": "Wireless Mouse",
  "description": "Ergonomic wireless mouse with USB receiver",
  "price": 29.99
}

### Query all products
GET http://localhost:8087/products

### Update the product
PUT http://localhost:8087/products/prod-001
Content-Type: application/json

{
  "name": "Wireless Mouse Pro",
  "description": "Premium ergonomic wireless mouse with Bluetooth 5.0",
  "price": 49.99
}
```

## Project Structure

```
spring-boot-cqrs/
├── pom.xml
├── README.md
├── test.http
└── src/
    ├── main/java/com/example/cqrs/
    │   ├── CqrsApplication.java
    │   ├── aggregate/ProductAggregate.java
    │   ├── command/
    │   │   ├── CreateProductCommand.java
    │   │   ├── UpdateProductCommand.java
    │   │   ├── DeleteProductCommand.java
    │   │   └── ProductCommandHandler.java
    │   ├── event/
    │   │   ├── ProductCreatedEvent.java
    │   │   ├── ProductUpdatedEvent.java
    │   │   └── ProductDeletedEvent.java
    │   ├── query/
    │   │   ├── GetProductQuery.java
    │   │   ├── GetAllProductsQuery.java
    │   │   └── ProductQueryHandler.java
    │   ├── model/ProductView.java
    │   └── controller/ProductController.java
    ├── main/resources/
    │   └── application.yml
    └── test/java/com/example/cqrs/
        └── CqrsIntegrationTest.java
```
