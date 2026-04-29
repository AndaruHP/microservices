# Spring Boot + Resilience4j

A Spring Boot project demonstrating five key resilience patterns using Resilience4j to build fault-tolerant microservices.

## Quick Start

1. Start the application:
   ```bash
   mvn spring-boot:run
   ```

2. Open `test.http` in your IDE (IntelliJ IDEA or VS Code with REST Client) and run the requests.

## Tech Stack

- Java 21
- Spring Boot 3.3.0
- Resilience4j 2.2.0
- Micrometer + Prometheus (metrics)
- Maven

## What You'll Learn

- Circuit breaker — prevents cascading failures by blocking calls to failing services (CLOSED → OPEN → HALF_OPEN → CLOSED)
- Bulkhead isolation — limits concurrent calls so one slow dependency doesn't exhaust all threads
- Retry with backoff — automatically retries transient failures with configurable wait durations
- Rate limiter — restricts calls to a service within a time window
- Time limiter — cancels long-running operations that exceed a timeout threshold

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| POST | `/resilience/circuit-breaker` | Test circuit breaker pattern |
| POST | `/resilience/bulkhead` | Test bulkhead isolation |
| POST | `/resilience/rate-limiter` | Test rate limiting |
| POST | `/resilience/time-limiter` | Test time limiting |
| POST | `/resilience/external-service/fail` | Set external service to fail mode |
| POST | `/resilience/external-service/recover` | Set external service to recover mode |
| GET | `/resilience/external-service/count` | Get external service call count |
| GET | `/actuator/health` | Health check with resilience details |
| GET | `/actuator/prometheus` | Prometheus metrics |

## Demo

```http
### Step 1: Set external service to fail mode
POST http://localhost:8089/resilience/external-service/fail
Content-Type: application/json

{
  "mode": "fail",
  "reason": "Simulated external service failure"
}

### Step 2: Call circuit breaker (will fail, then circuit opens)
POST http://localhost:8089/resilience/circuit-breaker
Content-Type: application/json

{
  "operation": "test",
  "simulateFailure": true
}

### Step 3: Recover the external service
POST http://localhost:8089/resilience/external-service/recover
Content-Type: application/json

{
  "mode": "recover",
  "reason": "External service recovered"
}
```

## Project Structure

```
spring-boot-resilience4j/
├── pom.xml
├── README.md
├── test.http
└── src/
    ├── main/java/com/example/resilience/
    │   ├── ResilienceApplication.java
    │   ├── controller/
    │   │   └── ResilienceController.java
    │   ├── service/
    │   │   ├── ResilientService.java
    │   │   └── ExternalService.java
    │   └── config/
    │       └── ResilienceConfig.java
    ├── main/resources/
    │   └── application.yml
    └── test/java/com/example/resilience/
        └── ResilienceIntegrationTest.java
```
