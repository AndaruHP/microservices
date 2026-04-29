# Spring Boot Redis Advanced

Advanced Redis patterns with Spring Boot: distributed locks (Redlock), rate limiting, caching strategies, and Pub/Sub messaging.

## Quick Start

1. Start Redis:
   ```bash
   docker-compose up -d
   ```
   This starts a Redis 7 Alpine container on port `6379` with persistence enabled.

2. Start the application:
   ```bash
   mvn spring-boot:run
   ```

3. Open `test.http` in your IDE (IntelliJ IDEA or VS Code with REST Client) and run the requests.

## Tech Stack

- Java 21
- Spring Boot 3.3.0
- Spring Data Redis (RedisTemplate, caching abstraction)
- Redisson (Redlock distributed locks)
- Lombok
- Maven

## What You'll Learn

- Distributed locks (Redlock) — acquire/release locks across service instances using Redisson
- Rate limiting — token bucket / sliding window rate limiting with Redis counters
- Caching strategies — cache-aside pattern with `@Cacheable`, `@CachePut`, `@CacheEvict`
- Redis Pub/Sub — publish messages to channels, listen with `MessageListenerAdapter`

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/data/{key}` | Store data in Redis |
| GET | `/data/{key}` | Retrieve data from Redis |
| DELETE | `/data/{key}` | Evict data from Redis |
| POST | `/data/notify` | Publish a Pub/Sub message |
| GET | `/rate-limit/{clientId}` | Check rate limit status for a client |
| POST | `/locks/acquire/{lockKey}` | Acquire a distributed lock |
| POST | `/locks/execute/{lockKey}` | Execute an operation with a distributed lock |

## Demo

```http
### Store data in Redis
POST http://localhost:8088/data/user:1001
Content-Type: application/json

{
  "name": "John Doe",
  "email": "john@example.com",
  "role": "admin"
}

### Retrieve cached data
GET http://localhost:8088/data/user:1001

### Acquire a distributed lock
POST http://localhost:8088/locks/acquire/my-resource-lock
Content-Type: application/json

{
  "leaseTime": 30,
  "unit": "SECONDS"
}
```

## Project Structure

```
spring-boot-redis-advanced/
├── docker-compose.yml
├── pom.xml
├── README.md
├── test.http
└── src/
    ├── main/java/com/example/redis/
    │   ├── RedisApplication.java
    │   ├── config/
    │   │   └── RedisConfig.java
    │   ├── controller/
    │   │   ├── DataController.java
    │   │   ├── LockController.java
    │   │   └── RateLimitController.java
    │   ├── service/
    │   │   ├── CacheService.java
    │   │   ├── LockService.java
    │   │   ├── RateLimitService.java
    │   │   └── NotificationService.java
    │   └── model/
    │       └── NotificationMessage.java
    ├── main/resources/
    │   └── application.yml
    └── test/java/com/example/redis/
        └── RedisIntegrationTest.java
```
