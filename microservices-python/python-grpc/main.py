import logging
import threading

import uvicorn
from fastapi import FastAPI, HTTPException
from models import OrderRequestREST, OrderResponseREST

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Python gRPC Microservice")

grpc_orders = []


@app.on_event("startup")
async def startup():
    try:
        from grpc_server import serve
        threading.Thread(target=lambda: serve(9090), daemon=True).start()
        logger.info("gRPC server started on port 9090")
    except Exception as e:
        logger.warning("gRPC server could not start: %s", e)


@app.post("/api/orders", response_model=OrderResponseREST)
async def create_order(order: OrderRequestREST):
    import uuid

    order_id = str(uuid.uuid4())
    result = {
        "order_id": order_id,
        "customer": order.customer,
        "item": order.item,
        "quantity": order.quantity,
        "status": "created",
    }
    grpc_orders.append(result)
    logger.info("REST order created: %s", order_id)
    return OrderResponseREST(**result)


@app.get("/api/orders/{customer}")
async def get_orders(customer: str):
    filtered = [o for o in grpc_orders if o["customer"] == customer]
    return {"customer": customer, "orders": filtered}


@app.get("/health")
async def health():
    return {"status": "ok"}


if __name__ == "__main__":
    uvicorn.run("main:app", host="0.0.0.0", port=8083, reload=True)
