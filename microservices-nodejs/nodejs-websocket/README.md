# Node.js WebSocket Microservice

Express + WebSocket multi-room chat service.

## Quick Start

```bash
npm install
npm start
```

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP | Express 4 |
| WebSocket | ws 8.x |

## What You'll Learn

- WebSocket server with room-based architecture
- Multi-room chat with broadcast
- Room lifecycle management
- Real-time client presence tracking

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| POST | /rooms | Create a chat room |
| GET | /rooms | List all rooms |
| DELETE | /rooms/{name} | Delete a room |
| WS | /ws?room={name} | Connect to a room |

## Demo

```bash
# Create a room
curl -X POST http://localhost:8082/rooms \
  -H "Content-Type: application/json" \
  -d '{"name":"general"}'

# Connect via WebSocket
wscat -c "ws://localhost:8082/ws?room=general"
# Then send: {"content": "Hello!"}
```

## Project Structure

```
nodejs-websocket/
├── src/
│   ├── index.js        # Express + HTTP server entry
│   ├── websocket.js    # WebSocket server logic
│   ├── room.js         # Room management
│   └── models.js       # Validation
├── test.http
├── package.json
└── README.md
```
