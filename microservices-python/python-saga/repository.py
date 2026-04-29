import logging
from typing import Optional
from models import Order, OrderStatus, OutboxEvent

logger = logging.getLogger(__name__)

orders_db: dict[str, Order] = {}
outbox_db: dict[str, OutboxEvent] = {}


class Repository:
    async def save_order(self, order: Order) -> Order:
        orders_db[order.id] = order
        logger.info(f"Order saved: {order.id}")
        return order

    async def get_order(self, order_id: str) -> Optional[Order]:
        return orders_db.get(order_id)

    async def update_order_status(self, order_id: str, status: OrderStatus) -> Optional[Order]:
        order = orders_db.get(order_id)
        if order:
            from datetime import datetime
            order.status = status
            order.updated_at = datetime.utcnow()
            logger.info(f"Order {order_id} status updated to {status}")
        return order

    async def save_outbox_event(self, event: OutboxEvent) -> OutboxEvent:
        outbox_db[event.id] = event
        logger.info(f"Outbox event saved: {event.id}")
        return event

    async def get_pending_outbox_events(self) -> list[OutboxEvent]:
        return [e for e in outbox_db.values() if e.status == "pending"]

    async def mark_outbox_sent(self, event_id: str):
        if event_id in outbox_db:
            outbox_db[event_id].status = "sent"
