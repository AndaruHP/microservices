# Spring Boot WebSocket — Real-Time Multi-Room Chat

Real-time bidirectional communication using WebSocket with STOMP protocol and multi-room chat support.

## Quick Start

1. **Run the application** — Execute `mvn spring-boot:run` to start the Spring Boot app on port 8082. No Docker required.
2. **Open the demo UI** — Navigate to http://localhost:8082 in your browser. Enter a username and room ID, then click **Connect** to join.
3. **Test the REST API** — Open `test.http` in your IDE and run the requests:
   - **VS Code**: Install the "REST Client" extension, then click **Send Request**.
   - **IntelliJ**: Use the built-in HTTP Client and click the green play button.

> **WebSocket testing**: The `/ws` endpoint cannot be tested via HTTP. Use `wscat` (`npm install -g wscat && wscat -c ws://localhost:8082/ws`), Postman, or the browser demo UI.

## Tech Stack

- **Spring Boot 3.x** — Application framework
- **WebSocket** — Full-duplex communication over a single TCP connection
- **STOMP** — Simple Text Oriented Messaging Protocol for structured messaging
- **SockJS** — WebSocket emulation library for browser fallback compatibility

## What You'll Learn

- Real-time bidirectional communication between client and server
- Publish/subscribe messaging patterns with topic-based routing
- Multi-room chat with room isolation
- STOMP message mapping and destination variables
- Spring WebSocket configuration with an in-memory message broker

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/actuator/health` | Health check endpoint |
| `POST` | `/rooms` | Create a new chat room |
| `GET` | `/rooms` | List all available chat rooms |
| `DELETE` | `/rooms/{name}` | Delete a chat room by name |
| `WS` | `/ws` | WebSocket endpoint (STOMP over SockJS) |

## Demo

**Create a chat room:**

```http
POST http://localhost:8082/rooms
Content-Type: application/json

{"name": "general"}
```

**List all rooms:**

```http
GET http://localhost:8082/rooms
```

**Response:**

```json
[{"name": "general", "createdAt": "2025-01-15T10:30:00"}]
```

**WebSocket chat flow:**

1. Connect to `ws://localhost:8082/ws` via SockJS/STOMP
2. Subscribe to `/topic/room/{roomId}` to receive messages
3. Send messages to `/app/chat/{roomId}` — broadcast to all room subscribers
4. Join/leave rooms via `/app/chat/{roomId}/join` and `/app/chat/{roomId}/leave`

## Project Structure

```
spring-boot-websocket/
├── pom.xml
├── test.http                   # API test requests
└── src/main/java/com/example/websocket/
    ├── WebSocketApplication.java
    ├── config/WebSocketConfig.java
    ├── controller/ChatController.java
    ├── controller/RoomController.java
    └── model/ChatMessage.java
```
