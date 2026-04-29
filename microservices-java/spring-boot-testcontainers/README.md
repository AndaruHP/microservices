# Spring Boot + Testcontainers

An integration testing project using Testcontainers for real PostgreSQL databases, WireMock for contract testing, and multi-service test orchestration.

## Quick Start

1. **Run the integration tests:**
   ```bash
   mvn test
   ```
   Testcontainers automatically starts PostgreSQL and Redis, runs all tests, then tears down the containers.

2. **Run the application manually (optional):**
   ```bash
   mvn spring-boot:run
   ```
   The app starts on port **8093** with Testcontainers auto-starting PostgreSQL and Redis.

3. **Open `test.http` in your IDE and run requests:**
   - IntelliJ: Click the green play button next to each request.
   - VS Code: Install the "REST Client" extension, then click "Send Request".

## Tech Stack

- **Spring Boot 3.x** — Application framework
- **Java 21** — Runtime
- **Testcontainers** — Containerized test dependencies
- **WireMock** — HTTP contract testing
- **Spring Data JPA** — Database access with Hibernate
- **PostgreSQL 16** — Production-grade test database
- **JUnit 5** — Test framework
- **AssertJ** — Fluent assertions

## What You'll Learn

- Containerized integration tests with real databases instead of H2 in-memory
- JPA mapping verification, query testing, and constraint validation against real PostgreSQL
- Contract testing with WireMock for external service clients
- Test isolation: each test gets a fresh container with no shared state
- Dynamic property injection using `@DynamicPropertySource`

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `POST` | `/products` | Create a new product |
| `GET` | `/products/{id}` | Get product by ID |
| `GET` | `/products` | Get all products |
| `PUT` | `/products/{id}/stock` | Update product stock |
| `DELETE` | `/products/{id}` | Delete a product |

## Demo

**Create a product:**
```bash
curl -X POST http://localhost:8093/products \
  -H "Content-Type: application/json" \
  -d '{"name":"Wireless Mouse","price":29.99,"stock":150,"category":"Electronics"}'
```

**Get all products:**
```bash
curl http://localhost:8093/products
```

**Run the full test suite:**
```bash
mvn test
```
Watch Testcontainers spin up PostgreSQL and Redis, run all tests, then shut down automatically.

## Project Structure

```
spring-boot-testcontainers/
├── pom.xml
├── test.http
└── src/
    ├── main/java/com/example/testcontainers/
    │   ├── TestcontainersApplication.java
    │   ├── model/Product.java
    │   ├── repository/ProductRepository.java
    │   ├── service/
    │   │   ├── ProductService.java
    │   │   └── ExternalCatalogService.java
    │   └── controller/ProductController.java
    └── test/java/com/example/testcontainers/
        ├── ProductRepositoryTest.java
        ├── ProductServiceTest.java
        └── ExternalCatalogWireMockTest.java
```
