# Python SSE Service

FastAPI Server-Sent Events microservice with real-time event streaming and type filtering.

## Quick Start

```bash
cd python-sse
pip install -r requirements.txt
uvicorn main:app --port 8085
```

## Tech Stack

- **FastAPI** — Async HTTP framework
- **sse-starlette** — SSE support for Starlette/FastAPI
- **asyncio** — Async event loop for producer/consumer
- **uvicorn** — ASGI server

## What You'll Learn

- Server-Sent Events (SSE) protocol
- Real-time event streaming with backpressure handling
- Event type filtering
- Async producer-consumer patterns

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/stream/events` | Stream all events via SSE |
| GET | `/stream/events/{type}` | Stream filtered events via SSE |
| GET | `/events` | Get event info and types |
| GET | `/events/count` | Get total event count |
| GET | `/health` | Health check |

## Demo

```bash
# Stream all events
curl -N http://localhost:8085/stream/events

# Stream only order events
curl -N http://localhost:8085/stream/events/order

# Check event count
curl http://localhost:8085/events/count
```

## Project Structure

```
python-sse/
├── main.py            # FastAPI entry + SSE routes
├── event_service.py   # Event producer + subscriber management
├── sse_handler.py     # SSE stream formatting
├── models.py          # Event model + factory
├── requirements.txt
├── test.http
└── README.md
```
