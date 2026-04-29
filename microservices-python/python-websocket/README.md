# Python WebSocket Microservice

## Quick Start

```bash
pip install -r requirements.txt
python main.py
```

## Tech Stack

- **HTTP:** FastAPI + uvicorn
- **WebSocket:** FastAPI built-in WebSocket support
- **Validation:** Pydantic

## What You'll Learn

- WebSocket connection management with rooms
- Broadcasting messages to multiple clients
- Room lifecycle (create, list, delete)
- Handling concurrent WebSocket connections

## API

| Method | Endpoint          | Description        |
|--------|-------------------|--------------------|
| GET    | /health           | Health check       |
| POST   | /rooms            | Create a room      |
| GET    | /rooms            | List all rooms     |
| DELETE | /rooms/{name}     | Delete a room      |
| WS     | /ws               | WebSocket endpoint |

## Demo

```bash
# Create a room
curl -X POST http://localhost:8082/rooms -H "Content-Type: application/json" -d '{"name":"general"}'

# WebSocket connect (use wscat or a client)
wscat -c ws://localhost:8082/ws
# Then send: {"room":"general","user":"alice","content":"hello"}
```

## Project Structure

```
python-websocket/
├── main.py                  # FastAPI entry point
├── websocket_handler.py     # Connection manager
├── room.py                  # Room CRUD
├── models.py                # Pydantic models
├── requirements.txt
├── test.http
└── README.md
```
