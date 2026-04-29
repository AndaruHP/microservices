import logging
from typing import Optional
import repository

logger = logging.getLogger(__name__)


async def create_product(name: str, price: float, stock: int) -> dict:
    return await repository.create_product(name, price, stock)


async def get_product(product_id: str) -> Optional[dict]:
    return await repository.get_product(product_id)


async def update_product(product_id: str, name: Optional[str], price: Optional[float], stock: Optional[int]) -> Optional[dict]:
    return await repository.update_product(product_id, name, price, stock)


async def delete_product(product_id: str) -> bool:
    return await repository.delete_product(product_id)
