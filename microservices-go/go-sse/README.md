# go-sse

Server-Sent Events (SSE) real-time event feed built with Go and Gin.

## Quick Start

```bash
go mod tidy
go run .
```

Server runs on `http://localhost:8085`.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP | Gin |
| SSE | native text/event-stream |
| Logging | slog |

## What You'll Learn

- SSE streaming with Gin
- Event filtering by type
- Backpressure handling with buffered channels
- Event history management

## API Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/stream/events` | SSE stream of all events |
| GET | `/stream/events/:type` | SSE stream filtered by type |
| GET | `/events` | Full event history (JSON) |
| GET | `/events/count` | Total event count |

## Demo

```bash
# Stream all events
curl -N http://localhost:8085/stream/events

# Stream only order events
curl -N http://localhost:8085/stream/events/order

# Get event history
curl http://localhost:8085/events

# Get event count
curl http://localhost:8085/events/count
```

## Project Structure

```
go-sse/
├── main.go            # Gin server entry
├── event_service.go   # Event production & storage
├── sse_handler.go     # SSE streaming handlers
├── models.go          # Event model
├── test.http          # HTTP test file
└── README.md
```
