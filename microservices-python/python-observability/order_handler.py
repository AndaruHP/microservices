import logging
from fastapi import APIRouter, HTTPException
from models import OrderCreate, Order
import order_service
import metrics

logger = logging.getLogger(__name__)

router = APIRouter(prefix="/orders", tags=["orders"])


@router.post("/", response_model=Order, status_code=201)
async def create_order(order: OrderCreate):
    metrics.orders_in_progress.inc()
    try:
        with metrics.Timer(metrics.order_processing_time):
            created = await order_service.create_order(
                product=order.product,
                quantity=order.quantity,
                customer=order.customer
            )
            metrics.orders_created.labels(product=order.product).inc()
            return created
    finally:
        metrics.orders_in_progress.dec()


@router.get("/count")
async def order_count():
    count = await order_service.get_order_count()
    return {"count": count}


@router.get("/{order_id}", response_model=Order)
async def get_order(order_id: str):
    order = await order_service.get_order(order_id)
    if not order:
        raise HTTPException(status_code=404, detail="Order not found")
    return order
