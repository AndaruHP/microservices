# nodejs-sse

Server-Sent Events microservice with real-time event feed and type filtering.

## Quick Start

```bash
npm install
npm start
```

Server runs on **http://localhost:8085**

## Tech Stack

| Technology | Purpose |
|---|---|
| Express | HTTP server |
| Native SSE | Real-time streaming |
| Jest + Supertest | Testing |

## What You'll Learn

- Server-Sent Events protocol implementation
- Express streaming with `text/event-stream`
- Event filtering by type
- Subscriber management and cleanup
- Backpressure handling

## API Endpoints

| Method | Endpoint | Description |
|---|---|---|
| GET | /stream/events | SSE stream (all events) |
| GET | /stream/events/{type} | SSE stream (filtered by type) |
| GET | /events | Recent events as JSON |
| GET | /events/count | Total event count |

## Demo

Open multiple terminals to test streaming:

```bash
# Terminal 1: All events
curl http://localhost:8085/stream/events

# Terminal 2: Filtered events
curl http://localhost:8085/stream/events/order

# Terminal 3: Check event count
curl http://localhost:8085/events/count
```

Events are generated every 2 seconds with types: `order`, `payment`, `shipping`, `notification`.

## Project Structure

```
src/
  index.js          # Express entry point
  eventService.js   # Event generation and subscriber management
  sseHandler.js     # SSE stream handlers
  models.js         # Constants and event types
```
