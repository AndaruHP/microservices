from pydantic import BaseModel, Field
from typing import Optional
from datetime import datetime


class OrderCreate(BaseModel):
    product: str = Field(..., min_length=1)
    quantity: int = Field(..., gt=0)
    customer: str = Field(..., min_length=1)


class Order(BaseModel):
    id: str
    product: str
    quantity: int
    customer: str
    status: str = "created"
    created_at: datetime = Field(default_factory=datetime.utcnow)
