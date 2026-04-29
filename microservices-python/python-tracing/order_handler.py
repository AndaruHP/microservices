import logging
from fastapi import APIRouter, HTTPException
from models import OrderCreate, Order
import order_service

logger = logging.getLogger(__name__)

router = APIRouter(prefix="/orders", tags=["orders"])


@router.post("/", response_model=Order, status_code=201)
async def create_order(order: OrderCreate):
    created = await order_service.create_order(
        product=order.product,
        quantity=order.quantity,
        customer=order.customer
    )
    return created


@router.get("/{order_id}", response_model=Order)
async def get_order(order_id: str):
    order = await order_service.get_order(order_id)
    if not order:
        raise HTTPException(status_code=404, detail="Order not found")
    return order
