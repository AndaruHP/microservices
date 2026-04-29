import uuid
import logging
from datetime import datetime
from opentelemetry import trace
from models import Order

logger = logging.getLogger(__name__)
tracer = trace.get_tracer("order_service")

_orders: dict[str, Order] = {}


async def create_order(product: str, quantity: int, customer: str) -> Order:
    with tracer.start_as_current_span("create_order") as span:
        order_id = str(uuid.uuid4())
        order = Order(
            id=order_id,
            product=product,
            quantity=quantity,
            customer=customer,
            created_at=datetime.utcnow()
        )
        _orders[order_id] = order
        span.set_attribute("order.id", order_id)
        span.set_attribute("order.product", product)
        logger.info(f"Order created: {order_id}")
        return order


async def get_order(order_id: str) -> Order | None:
    with tracer.start_as_current_span("get_order") as span:
        span.set_attribute("order.id", order_id)
        order = _orders.get(order_id)
        if order:
            span.set_status(trace.Status(trace.StatusCode.OK))
        else:
            span.set_status(trace.Status(trace.StatusCode.ERROR, "Order not found"))
        return order
