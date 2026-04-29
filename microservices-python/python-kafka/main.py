import logging
import threading

from fastapi import FastAPI, HTTPException
from models import OrderRequest, OrderResponse
from producer import send_order

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Python Kafka Microservice")


@app.on_event("startup")
async def startup():
    threading.Thread(
        target=lambda: None,
        daemon=True,
    ).start()
    logger.info("Kafka microservice started on port 8080")


@app.post("/orders", response_model=OrderResponse)
async def create_order(order: OrderRequest):
    try:
        result = send_order(order.item)
        return OrderResponse(**result)
    except Exception as e:
        logger.error("Failed to send order: %s", e)
        raise HTTPException(status_code=500, detail=str(e))


@app.get("/health")
async def health():
    return {"status": "ok"}


if __name__ == "__main__":
    import uvicorn

    uvicorn.run("main:app", host="0.0.0.0", port=8080, reload=True)
