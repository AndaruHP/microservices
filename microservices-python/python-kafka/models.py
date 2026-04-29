from pydantic import BaseModel


class OrderRequest(BaseModel):
    item: str


class OrderResponse(BaseModel):
    order_id: str
    item: str
    status: str
