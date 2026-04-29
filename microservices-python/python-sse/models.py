import logging
from pydantic import BaseModel
from typing import Optional
from datetime import datetime
from enum import Enum


class EventType(str, Enum):
    ORDER = "order"
    PAYMENT = "payment"
    NOTIFICATION = "notification"
    SYSTEM = "system"


class EventModel(BaseModel):
    id: int
    type: EventType
    message: str
    timestamp: datetime
    data: Optional[dict] = None


event_counter = 0


def create_event(event_type: EventType, message: str, data: Optional[dict] = None) -> EventModel:
    global event_counter
    event_counter += 1
    return EventModel(
        id=event_counter,
        type=event_type,
        message=message,
        timestamp=datetime.utcnow(),
        data=data,
    )
