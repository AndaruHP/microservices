from pydantic import BaseModel


class RoomCreate(BaseModel):
    name: str


class ChatMessage(BaseModel):
    room: str
    user: str
    content: str
