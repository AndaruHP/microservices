import uuid
import logging
from datetime import datetime
from models import Order

logger = logging.getLogger(__name__)

_orders: dict[str, Order] = {}


async def create_order(product: str, quantity: int, customer: str) -> Order:
    order_id = str(uuid.uuid4())
    order = Order(
        id=order_id,
        product=product,
        quantity=quantity,
        customer=customer,
        created_at=datetime.utcnow()
    )
    _orders[order_id] = order
    logger.info(f"Order created: {order_id}")
    return order


async def get_order(order_id: str) -> Order | None:
    return _orders.get(order_id)


async def get_order_count() -> int:
    return len(_orders)
