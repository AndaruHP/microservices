from pydantic import BaseModel, Field
from typing import Any, Optional


class DataValue(BaseModel):
    value: Any


class Notification(BaseModel):
    channel: str
    message: dict


class LockRequest(BaseModel):
    ttl: int = 10
    lock_id: Optional[str] = None


class RateLimitResponse(BaseModel):
    client_id: str
    allowed: bool
    remaining: int
