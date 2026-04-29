import logging
from contextlib import asynccontextmanager
from fastapi import FastAPI, HTTPException
from pydantic import BaseModel
from models import Order, OrderStatus
from repository import Repository
from saga_service import SagaService
from order_service import OrderService
from outbox_service import OutboxService
from event_listener import EventListener

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)


class CreateOrderRequest(BaseModel):
    customer_id: str
    product_id: str
    quantity: int
    total_amount: float


repository = Repository()
order_service = OrderService(repository)
outbox_service = OutboxService(repository)
event_listener = EventListener(repository, outbox_service)


def build_saga() -> SagaService:
    saga = SagaService(repository)
    saga.add_step(
        "validate_order",
        order_service.validate_order,
        lambda order: order_service.cancel_inventory(order),
    )
    saga.add_step(
        "reserve_inventory",
        order_service.reserve_inventory,
        lambda order: order_service.cancel_inventory(order),
    )
    saga.add_step(
        "process_payment",
        order_service.process_payment,
        lambda order: order_service.refund_payment(order),
    )
    return saga


@asynccontextmanager
async def lifespan(app: FastAPI):
    logger.info("Saga service starting")
    yield
    logger.info("Saga service shutting down")


app = FastAPI(
    title="Python Saga Service",
    description="FastAPI Saga pattern with Transactional Outbox",
    version="1.0.0",
    lifespan=lifespan,
)


@app.post("/orders")
async def create_order(request: CreateOrderRequest):
    order = Order(
        customer_id=request.customer_id,
        product_id=request.product_id,
        quantity=request.quantity,
        total_amount=request.total_amount,
    )

    await repository.save_order(order)

    await outbox_service.create_outbox_event(
        event_type="order.created",
        aggregate_id=order.id,
        payload={"customer_id": order.customer_id, "product_id": order.product_id},
    )

    saga = build_saga()
    order = await saga.execute(order)

    await outbox_service.create_outbox_event(
        event_type=f"order.{order.status.value}",
        aggregate_id=order.id,
        payload={"status": order.status.value},
    )

    await event_listener.publish_pending_events()

    return order


@app.get("/orders/{order_id}")
async def get_order(order_id: str):
    order = await repository.get_order(order_id)
    if not order:
        raise HTTPException(status_code=404, detail="Order not found")
    return order


@app.get("/health")
async def health():
    return {"status": "ok"}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8086, reload=True)
