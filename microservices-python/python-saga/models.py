from pydantic import BaseModel
from typing import Optional
from enum import Enum
from datetime import datetime
import uuid


class OrderStatus(str, Enum):
    PENDING = "pending"
    PROCESSING = "processing"
    COMPLETED = "completed"
    FAILED = "failed"
    COMPENSATING = "compensating"
    COMPENSATED = "compensated"


class Order(BaseModel):
    id: str = uuid.uuid4().hex
    customer_id: str
    product_id: str
    quantity: int
    total_amount: float
    status: OrderStatus = OrderStatus.PENDING
    created_at: datetime = datetime.utcnow()
    updated_at: datetime = datetime.utcnow()


class OutboxEvent(BaseModel):
    id: str = uuid.uuid4().hex
    event_type: str
    aggregate_id: str
    payload: dict
    status: str = "pending"
    created_at: datetime = datetime.utcnow()
