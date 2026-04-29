import uuid
import logging
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel, Field
from typing import Optional
import httpx

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s"
)
logger = logging.getLogger("order-service")

app = FastAPI(title="Order Service", version="1.0.0")

INVENTORY_URL = "http://localhost:8095"

_orders: dict[str, dict] = {}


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


@app.post("/orders/", response_model=Order, status_code=201)
async def create_order(order: OrderCreate):
    async with httpx.AsyncClient() as client:
        resp = await client.get(f"{INVENTORY_URL}/inventory/{order.product_id}")
        if resp.status_code != 200:
            raise HTTPException(status_code=404, detail="Product not found in inventory")
        product = resp.json()
        if product["stock"] < order.quantity:
            raise HTTPException(status_code=400, detail="Insufficient stock")

    order_id = str(uuid.uuid4())
    order_data = {
        "id": order_id,
        "product_id": order.product_id,
        "quantity": order.quantity,
        "customer": order.customer,
        "status": "created"
    }
    _orders[order_id] = order_data
    logger.info(f"Order created: {order_id}")

    async with httpx.AsyncClient() as client:
        await client.put(
            f"{INVENTORY_URL}/inventory/{order.product_id}/reserve",
            json={"quantity": order.quantity}
        )

    return order_data


@app.get("/orders/{order_id}", response_model=Order)
async def get_order(order_id: str):
    order = _orders.get(order_id)
    if not order:
        raise HTTPException(status_code=404, detail="Order not found")
    return order


@app.get("/orders/", response_model=list[Order])
async def list_orders():
    return list(_orders.values())


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8094, reload=True)
