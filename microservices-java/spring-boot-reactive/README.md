# Spring Boot Reactive

Spring Boot + Reactive project using WebFlux, R2DBC, and Project Reactor — demonstrating non-blocking I/O, reactive streams, and backpressure strategies with PostgreSQL.

## Quick Start

1. Start PostgreSQL:
   ```bash
   docker-compose up -d
   ```
   This starts a PostgreSQL 16 container on port `5432` (database: `reactive`, user: `reactive`).

2. Start the application:
   ```bash
   mvn spring-boot:run
   ```

3. Open `test.http` in your IDE (IntelliJ IDEA or VS Code with REST Client) and run the requests.

## Tech Stack

- Java 21
- Spring Boot 3.3.0
- Spring WebFlux (reactive web framework on Netty)
- Project Reactor (Mono / Flux)
- R2DBC (non-blocking PostgreSQL driver)
- PostgreSQL 16
- Lombok
- Maven

## What You'll Learn

- Non-blocking I/O — event-loop model (Netty) handles many connections with few threads
- Mono and Flux — reactive types for 0..1 and 0..N elements
- Backpressure strategies — buffer, drop, latest, and rate-limiting to prevent memory exhaustion
- Reactive streams — Publisher, Subscriber, Subscription, Processor
- R2DBC — fully reactive database access returning Mono/Flux instead of blocking on JDBC

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/users` | Create a new user |
| GET | `/users` | Get all users |
| GET | `/users/{id}` | Get user by ID |
| PUT | `/users/{id}` | Update a user |
| DELETE | `/users/{id}` | Delete a user |
| GET | `/users/search` | Search users by name or email |
| GET | `/users/stream` | Stream users as Server-Sent Events |
| GET | `/users/count` | Get total user count |
| POST | `/users/bulk` | Bulk create users |
| GET | `/api/users` | Get all users (functional endpoint) |
| POST | `/api/users` | Create user (functional endpoint) |
| GET | `/api/users/{id}` | Get user by ID (functional endpoint) |

## Demo

```http
### Create a user
POST http://localhost:8090/users
Content-Type: application/json

{
  "name": "Alice Johnson",
  "email": "alice@example.com",
  "age": 28
}

### Get all users
GET http://localhost:8090/users

### Stream users via SSE
GET http://localhost:8090/users/stream
Accept: text/event-stream
```

## Project Structure

```
spring-boot-reactive/
├── docker-compose.yml
├── pom.xml
├── README.md
├── test.http
└── src/
    ├── main/java/com/example/reactive/
    │   ├── ReactiveApplication.java
    │   ├── config/
    │   │   └── RouterConfig.java
    │   ├── controller/
    │   │   └── UserController.java
    │   ├── handler/
    │   │   └── UserHandler.java
    │   ├── service/
    │   │   └── UserService.java
    │   ├── repository/
    │   │   └── UserRepository.java
    │   └── model/
    │       └── User.java
    ├── main/resources/
    │   ├── application.yml
    │   └── schema.sql
    └── test/java/com/example/reactive/
        └── ReactiveIntegrationTest.java
```
