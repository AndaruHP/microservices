import logging
from typing import Dict, Any
from uuid import uuid4
from aggregate import ProductAggregate
from event_store import event_store
from models import DomainEvent

logger = logging.getLogger(__name__)


class CommandHandler:
    @staticmethod
    def create_product(name: str, price: float, quantity: int) -> str:
        product_id = str(uuid4())
        aggregate = ProductAggregate(product_id)
        aggregate.create(name, price, quantity)
        logger.info(f"Product created: {product_id}")
        return product_id

    @staticmethod
    def update_product(product_id: str, updates: Dict[str, Any]) -> None:
        history = event_store.get_events(product_id)
        if not history:
            from fastapi import HTTPException
            raise HTTPException(status_code=404, detail="Product not found")
        aggregate = ProductAggregate.load_from_history(product_id, history)
        aggregate.update(updates)
        logger.info(f"Product updated: {product_id}")

    @staticmethod
    def delete_product(product_id: str) -> None:
        history = event_store.get_events(product_id)
        if not history:
            from fastapi import HTTPException
            raise HTTPException(status_code=404, detail="Product not found")
        aggregate = ProductAggregate.load_from_history(product_id, history)
        aggregate.delete()
        logger.info(f"Product deleted: {product_id}")


command_handler = CommandHandler()
