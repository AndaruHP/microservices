from pydantic import BaseModel, Field
from typing import Optional
from datetime import datetime
from uuid import UUID, uuid4


class ProductCreate(BaseModel):
    name: str
    price: float
    quantity: int = 0


class ProductUpdate(BaseModel):
    name: Optional[str] = None
    price: Optional[float] = None
    quantity: Optional[int] = None


class ProductResponse(BaseModel):
    id: str
    name: str
    price: float
    quantity: int
    version: int


class DomainEvent(BaseModel):
    id: str = Field(default_factory=lambda: str(uuid4()))
    aggregate_id: str
    event_type: str
    data: dict
    timestamp: datetime = Field(default_factory=datetime.utcnow)
    version: int
