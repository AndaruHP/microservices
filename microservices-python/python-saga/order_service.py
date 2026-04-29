import logging
from repository import Repository
from models import Order, OrderStatus

logger = logging.getLogger(__name__)


class OrderService:
    def __init__(self, repository: Repository):
        self.repository = repository

    async def validate_order(self, order: Order) -> Order:
        if order.quantity <= 0:
            raise ValueError("Quantity must be positive")
        if order.total_amount <= 0:
            raise ValueError("Total amount must be positive")
        logger.info(f"Order validated: {order.id}")
        return order

    async def reserve_inventory(self, order: Order) -> Order:
        logger.info(f"Inventory reserved for order {order.id}: {order.quantity} units of {order.product_id}")
        return order

    async def process_payment(self, order: Order) -> Order:
        logger.info(f"Payment processed for order {order.id}: ${order.total_amount}")
        return order

    async def cancel_inventory(self, order: Order) -> Order:
        logger.info(f"Inventory cancelled for order {order.id}: {order.quantity} units of {order.product_id}")
        return order

    async def refund_payment(self, order: Order) -> Order:
        logger.info(f"Payment refunded for order {order.id}: ${order.total_amount}")
        return order
