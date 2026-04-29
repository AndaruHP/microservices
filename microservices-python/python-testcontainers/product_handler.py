import logging
from fastapi import APIRouter, HTTPException
from models import ProductCreate, ProductUpdate, Product
import product_service

logger = logging.getLogger(__name__)

router = APIRouter(prefix="/products", tags=["products"])


@router.post("/", response_model=Product, status_code=201)
async def create_product(product: ProductCreate):
    created = await product_service.create_product(
        name=product.name,
        price=product.price,
        stock=product.stock
    )
    return created


@router.get("/{product_id}", response_model=Product)
async def get_product(product_id: str):
    product = await product_service.get_product(product_id)
    if not product:
        raise HTTPException(status_code=404, detail="Product not found")
    return product


@router.put("/{product_id}", response_model=Product)
async def update_product(product_id: str, product: ProductUpdate):
    updated = await product_service.update_product(
        product_id=product_id,
        name=product.name,
        price=product.price,
        stock=product.stock
    )
    if not updated:
        raise HTTPException(status_code=404, detail="Product not found")
    return updated


@router.delete("/{product_id}", status_code=204)
async def delete_product(product_id: str):
    deleted = await product_service.delete_product(product_id)
    if not deleted:
        raise HTTPException(status_code=404, detail="Product not found")
