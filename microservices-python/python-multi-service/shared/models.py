from pydantic import BaseModel, Field
from typing import Optional


class OrderCreate(BaseModel):
    product_id: str
    quantity: int = Field(..., gt=0)
    customer: str = Field(..., min_length=1)


class Order(BaseModel):
    id: str
    product_id: str
    quantity: int
    customer: str
    status: str = "created"


class InventoryItem(BaseModel):
    id: str
    name: str
    stock: int
    price: float


class InventoryUpdate(BaseModel):
    name: Optional[str] = None
    stock: Optional[int] = Field(None, ge=0)
    price: Optional[float] = Field(None, gt=0)
