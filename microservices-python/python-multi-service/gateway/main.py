import logging
from fastapi import FastAPI, HTTPException, Request
from pydantic import BaseModel, Field
from typing import Optional
import httpx

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s"
)
logger = logging.getLogger("gateway")

app = FastAPI(title="API Gateway", version="1.0.0")

ORDER_SERVICE = "http://localhost:8094"
INVENTORY_SERVICE = "http://localhost:8095"


class OrderCreate(BaseModel):
    product_id: str
    quantity: int = Field(..., gt=0)
    customer: str = Field(..., min_length=1)


@app.post("/gateway/orders", status_code=201)
async def gateway_create_order(order: OrderCreate):
    async with httpx.AsyncClient() as client:
        resp = await client.post(f"{ORDER_SERVICE}/orders/", json=order.model_dump())
        if resp.status_code != 201:
            raise HTTPException(status_code=resp.status_code, detail=resp.text)
        return resp.json()


@app.get("/gateway/orders/{order_id}")
async def gateway_get_order(order_id: str):
    async with httpx.AsyncClient() as client:
        resp = await client.get(f"{ORDER_SERVICE}/orders/{order_id}")
        if resp.status_code != 200:
            raise HTTPException(status_code=resp.status_code, detail=resp.text)
        return resp.json()


@app.get("/gateway/inventory/{item_id}")
async def gateway_get_inventory(item_id: str):
    async with httpx.AsyncClient() as client:
        resp = await client.get(f"{INVENTORY_SERVICE}/inventory/{item_id}")
        if resp.status_code != 200:
            raise HTTPException(status_code=resp.status_code, detail=resp.text)
        return resp.json()


@app.get("/gateway/inventory/")
async def gateway_list_inventory():
    async with httpx.AsyncClient() as client:
        resp = await client.get(f"{INVENTORY_SERVICE}/inventory/")
        if resp.status_code != 200:
            raise HTTPException(status_code=resp.status_code, detail=resp.text)
        return resp.json()


@app.get("/gateway/health")
async def health():
    async with httpx.AsyncClient() as client:
        try:
            r1 = await client.get(f"{ORDER_SERVICE}/orders/", timeout=2.0)
            r2 = await client.get(f"{INVENTORY_SERVICE}/inventory/", timeout=2.0)
            return {
                "status": "healthy",
                "order_service": "up" if r1.status_code == 200 else "down",
                "inventory_service": "up" if r2.status_code == 200 else "down"
            }
        except Exception as e:
            return {"status": "unhealthy", "error": str(e)}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8096, reload=True)
