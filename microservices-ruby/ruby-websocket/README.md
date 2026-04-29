# Ruby WebSocket Microservice

Real-time multi-room chat service using WebSockets with Sinatra and Faye.

## Tech Stack

| Component | Technology |
|-----------|------------|
| HTTP Framework | Sinatra |
| WebSocket | faye-websocket + EventMachine |
| Testing | RSpec |

## Quick Start

```bash
# Install dependencies
bundle install

# Start the service
bundle exec rackup config.ru -p 8082
```

## What You'll Learn

- WebSocket protocol with Ruby
- Real-time bidirectional communication
- Multi-room chat architecture
- Connection lifecycle management
- Broadcasting to multiple clients

## API

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Service info |
| GET | `/health` | Health check with room/connection stats |
| POST | `/rooms` | Create a chat room |
| GET | `/rooms` | List all rooms |
| DELETE | `/rooms/{name}` | Delete a room |
| GET | `/ws` | WebSocket endpoint |

## Demo

### REST API

```bash
# Create a room
curl -X POST http://localhost:8082/rooms \
  -H "Content-Type: application/json" \
  -d '{"name": "general"}'

# List rooms
curl http://localhost:8082/rooms

# Delete a room
curl -X DELETE http://localhost:8082/rooms/general
```

### WebSocket Chat

Connect to `ws://localhost:8082/ws` and send:

```json
// Join a room
{"type": "join", "room": "general", "user": "alice"}

// Send a message
{"type": "message", "room": "general", "user": "alice", "content": "Hello everyone!"}

// Leave a room
{"type": "leave", "room": "general", "user": "alice"}
```

## Project Structure

```
ruby-websocket/
├── app.rb                # Sinatra application
├── websocket_handler.rb  # WebSocket connection handler
├── room.rb               # Room model with user management
├── models.rb             # ChatMessage model
├── config.ru             # Rack config
├── Gemfile
├── test.http
└── spec/
    └── app_spec.rb
```
