# rust-websocket

Multi-room WebSocket chat server with Axum.

## Quick Start

```bash
cargo run
```

## Tech Stack

- **HTTP:** Axum with WebSocket support
- **WebSocket:** Built-in Axum WS
- **Async:** tokio
- **State:** tokio RwLock

## What You'll Learn

- WebSocket upgrade with Axum
- Multi-room chat architecture
- Message broadcasting
- Room lifecycle management

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /rooms | Create a chat room |
| GET | /rooms | List all rooms |
| DELETE | /rooms/{name} | Delete a room |
| WS | /ws | WebSocket connection |

## Demo

```bash
cargo run

# Create a room
curl -X POST http://localhost:8082/rooms \
  -H "Content-Type: application/json" \
  -d '{"name": "general"}'

# Connect with wscat
wscat -c ws://localhost:8082/ws
# Type username, then: JOIN general
```

## Project Structure

```
src/
  main.rs         — Entry point, Axum router
  websocket.rs    — WebSocket handler
  room.rs         — Room management
  handlers.rs     — HTTP handlers
  models.rs       — Request/response types
```
