# Spring Boot SSE — Server-Sent Events with WebFlux

Real-time event streaming using Server-Sent Events (SSE) with Spring WebFlux, demonstrating non-blocking server streaming, backpressure management, and event filtering.

## Quick Start

1. Run the application:
   ```bash
   mvn spring-boot:run
   ```

2. Open `test.http` in your IDE and run the requests, or open the demo page in your browser at:
   ```
   http://localhost:8085
   ```

   For SSE streams, use curl (IDE HTTP clients may buffer streaming responses):
   ```bash
   curl -N http://localhost:8085/stream/events
   ```

## Tech Stack

- Java 21
- Spring Boot 3.3.0
- Spring WebFlux
- Project Reactor
- Sinks (hot stream publishing)

## What You'll Learn

- Non-blocking server streaming — WebFlux handles SSE connections without blocking threads
- Backpressure handling — `Sinks.many().multicast().onBackpressureBuffer()` prevents memory issues with slow consumers
- Reconnection — Browser `EventSource` API automatically reconnects on connection loss
- Event filtering — Subscribe to specific event types via path parameters
- Hot vs Cold streams — `Sinks` creates hot streams that emit regardless of subscribers

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| GET | `/stream/events` | SSE stream of all events |
| GET | `/stream/events/{type}` | SSE stream filtered by event type |
| GET | `/events` | REST endpoint for event history |
| GET | `/events/count` | Total event count |

## Demo

### Stream all events

```bash
curl -N http://localhost:8085/stream/events
```

### Stream filtered events (e.g., trade events only)

```bash
curl -N http://localhost:8085/stream/events/trade
```

### Get event history snapshot

```bash
curl http://localhost:8085/events
```

## Project Structure

```
spring-boot-sse/
├── pom.xml
├── test.http
└── src/main/java/com/example/sse/
    ├── SseApplication.java
    ├── controller/
    │   └── EventController.java    # SSE endpoints + REST history
    ├── service/
    │   └── EventService.java       # Sink-based event publishing
    └── model/
        └── Event.java              # Event record
```
