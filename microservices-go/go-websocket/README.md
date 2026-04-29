# go-websocket

Go microservice demonstrating multi-room WebSocket chat with presence tracking.

## Quick Start

1. Run the service: `go run .`
2. Create a room: `curl -X POST http://localhost:8082/rooms -H "Content-Type: application/json" -d '{"name":"engineering"}'`
3. Connect via WebSocket: `wscat -c "ws://localhost:8082/ws?room=general&user_id=user1&username=Alice"`

## Tech Stack

- **HTTP:** Gin framework
- **WebSocket:** gorilla/websocket
- **Logging:** slog (Go 1.21+)

## What You'll Learn

- WebSocket upgrade from HTTP
- Multi-room chat architecture
- Broadcast messaging pattern
- Presence tracking (join/leave events)
- Concurrent-safe room management

## API Endpoints

| Method | Endpoint          | Description              |
|--------|-------------------|--------------------------|
| POST   | /rooms            | Create a chat room       |
| GET    | /rooms            | List all rooms           |
| DELETE | /rooms/{name}     | Delete a room            |
| GET    | /ws?room=&user_id=&username= | WebSocket connection |

## Demo

```bash
# Run service
go run .

# Create rooms
curl -X POST http://localhost:8082/rooms \
  -H "Content-Type: application/json" \
  -d '{"name":"engineering"}'

# List rooms
curl http://localhost:8082/rooms

# Connect via WebSocket (install wscat: npm i -g wscat)
wscat -c "ws://localhost:8082/ws?room=general&user_id=user1&username=Alice"
wscat -c "ws://localhost:8082/ws?room=general&user_id=user2&username=Bob"

# Send messages in wscat
{"type":"message","content":"Hello everyone!"}
```

## Project Structure

```
go-websocket/
├── main.go          # Entry point, Gin server, WS handler
├── websocket.go     # WebSocket connection, read/write pumps
├── room.go          # Room manager, broadcast loop
├── models.go        # Room, Client, Message structs
├── test.http        # HTTP test file
├── go.mod           # Go module definition
└── README.md        # This file
```
