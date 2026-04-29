import uuid
import logging
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel, Field
from typing import Optional

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s"
)
logger = logging.getLogger("inventory-service")

app = FastAPI(title="Inventory Service", version="1.0.0")

_inventory: dict[str, dict] = {}


class InventoryItem(BaseModel):
    id: str
    name: str
    stock: int
    price: float


class InventoryCreate(BaseModel):
    name: str = Field(..., min_length=1)
    stock: int = Field(..., ge=0)
    price: float = Field(..., gt=0)


class InventoryUpdate(BaseModel):
    name: Optional[str] = None
    stock: Optional[int] = Field(None, ge=0)
    price: Optional[float] = Field(None, gt=0)


@app.post("/inventory/", response_model=InventoryItem, status_code=201)
async def create_item(item: InventoryCreate):
    item_id = str(uuid.uuid4())
    item_data = {
        "id": item_id,
        "name": item.name,
        "stock": item.stock,
        "price": item.price
    }
    _inventory[item_id] = item_data
    logger.info(f"Inventory item created: {item_id}")
    return item_data


@app.get("/inventory/{item_id}", response_model=InventoryItem)
async def get_item(item_id: str):
    item = _inventory.get(item_id)
    if not item:
        raise HTTPException(status_code=404, detail="Item not found")
    return item


@app.get("/inventory/", response_model=list[InventoryItem])
async def list_items():
    return list(_inventory.values())


@app.put("/inventory/{item_id}", response_model=InventoryItem)
async def update_item(item_id: str, update: InventoryUpdate):
    item = _inventory.get(item_id)
    if not item:
        raise HTTPException(status_code=404, detail="Item not found")
    if update.name is not None:
        item["name"] = update.name
    if update.stock is not None:
        item["stock"] = update.stock
    if update.price is not None:
        item["price"] = update.price
    return item


@app.put("/inventory/{item_id}/reserve")
async def reserve_stock(item_id: str, body: dict):
    quantity = body.get("quantity", 0)
    item = _inventory.get(item_id)
    if not item:
        raise HTTPException(status_code=404, detail="Item not found")
    if item["stock"] < quantity:
        raise HTTPException(status_code=400, detail="Insufficient stock")
    item["stock"] -= quantity
    logger.info(f"Reserved {quantity} of {item_id}, new stock: {item['stock']}")
    return {"stock": item["stock"]}


@app.delete("/inventory/{item_id}", status_code=204)
async def delete_item(item_id: str):
    if item_id not in _inventory:
        raise HTTPException(status_code=404, detail="Item not found")
    del _inventory[item_id]
    logger.info(f"Inventory item deleted: {item_id}")


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8095, reload=True)
