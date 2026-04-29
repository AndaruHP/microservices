# ruby-sse

Real-time event streaming with Server-Sent Events (SSE) built on Sinatra.

## Quick Start

```bash
cd ruby-sse
bundle install
ruby app.rb
```

## Tech Stack

- **HTTP**: Sinatra
- **Streaming**: Native Rack streaming (SSE)
- **Server**: Puma

## What You'll Learn

- Server-Sent Events (SSE) protocol
- Rack streaming with `stream keep_open: true`
- Thread-safe pub/sub with Queue and Mutex
- Event filtering by type
- Backpressure handling in streaming

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Health check |
| GET | `/stream/events` | SSE stream (all events) |
| GET | `/stream/events/:type` | SSE stream (filtered by type) |
| GET | `/stream/events?type=X` | SSE stream (query filter) |
| GET | `/events` | Recent events (HTTP) |
| GET | `/events/count` | Total event count |
| POST | `/events/publish` | Publish a custom event |

## Demo

```bash
# Stream all events
curl -N http://localhost:8085/stream/events

# Stream order events only
curl -N http://localhost:8085/stream/events/order

# Get recent events
curl http://localhost:8085/events
```

## Project Structure

```
ruby-sse/
├── Gemfile
├── config.ru
├── app.rb           # Sinatra entry point
├── event_service.rb # Pub/sub engine
├── sse_handler.rb   # SSE streaming handler
├── models.rb        # Event struct
├── test.http
└── README.md
```
