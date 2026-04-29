import json
import logging

from fastapi import FastAPI, HTTPException, WebSocket, WebSocketDisconnect
from models import ChatMessage, RoomCreate
from room import create_room, delete_room, list_rooms
from websocket_handler import manager

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Python WebSocket Microservice")


@app.post("/rooms")
async def create_room_endpoint(room: RoomCreate):
    if not create_room(room.name):
        raise HTTPException(status_code=409, detail=f"Room '{room.name}' already exists")
    return {"name": room.name, "status": "created"}


@app.get("/rooms")
async def list_rooms_endpoint():
    return {"rooms": list_rooms()}


@app.delete("/rooms/{name}")
async def delete_room_endpoint(name: str):
    if not delete_room(name):
        raise HTTPException(status_code=404, detail=f"Room '{name}' not found")
    return {"name": name, "status": "deleted"}


@app.websocket("/ws")
async def websocket_endpoint(websocket: WebSocket):
    await websocket.accept()
    try:
        while True:
            data = await websocket.receive_text()
            try:
                message = json.loads(data)
                chat_msg = ChatMessage(**message)
            except Exception:
                await websocket.send_text(json.dumps({"error": "Invalid message format"}))
                continue

            await manager.connect(chat_msg.room, websocket)
            broadcast_msg = json.dumps({
                "room": chat_msg.room,
                "user": chat_msg.user,
                "content": chat_msg.content,
            })
            await manager.broadcast(chat_msg.room, broadcast_msg)

    except WebSocketDisconnect:
        logger.info("WebSocket disconnected")
    except Exception as e:
        logger.error("WebSocket error: %s", e)


@app.get("/health")
async def health():
    return {"status": "ok"}


if __name__ == "__main__":
    import uvicorn

    uvicorn.run("main:app", host="0.0.0.0", port=8082, reload=True)
