from pydantic import BaseModel


class OrderRequestREST(BaseModel):
    customer: str
    item: str
    quantity: int = 1


class OrderResponseREST(BaseModel):
    order_id: str
    customer: str
    item: str
    quantity: int
    status: str
