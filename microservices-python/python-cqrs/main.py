import logging
from fastapi import FastAPI, HTTPException
from models import ProductCreate, ProductUpdate, ProductResponse
from command_handler import command_handler
from query_handler import query_handler

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
)
logger = logging.getLogger(__name__)

app = FastAPI(title="CQRS Microservice", version="1.0.0")


@app.post("/products", response_model=str, status_code=201)
async def create_product(product: ProductCreate):
    product_id = command_handler.create_product(product.name, product.price, product.quantity)
    return product_id


@app.put("/products/{product_id}", status_code=200)
async def update_product(product_id: str, product: ProductUpdate):
    updates = product.model_dump(exclude_none=True)
    if not updates:
        raise HTTPException(status_code=400, detail="No fields to update")
    command_handler.update_product(product_id, updates)
    return {"message": "Product updated", "id": product_id}


@app.delete("/products/{product_id}", status_code=200)
async def delete_product(product_id: str):
    command_handler.delete_product(product_id)
    return {"message": "Product deleted", "id": product_id}


@app.get("/products/{product_id}", response_model=ProductResponse)
async def get_product(product_id: str):
    return query_handler.get_product(product_id)


@app.get("/products", response_model=list[ProductResponse])
async def list_products():
    return query_handler.list_products()


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8087, reload=True)
