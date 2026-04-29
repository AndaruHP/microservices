import logging
import threading

from fastapi import FastAPI, HTTPException

from models import MessageRequest, MessageResponse
from producer import publish_message

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Python RabbitMQ Microservice")


@app.on_event("startup")
async def startup():
    logger.info("RabbitMQ microservice started on port 8081")


@app.post("/messages", response_model=MessageResponse)
async def create_message(msg: MessageRequest):
    try:
        result = publish_message(msg.content)
        return MessageResponse(**result)
    except Exception as e:
        logger.error("Failed to publish message: %s", e)
        raise HTTPException(status_code=500, detail=str(e))


@app.get("/health")
async def health():
    return {"status": "ok"}


if __name__ == "__main__":
    import uvicorn

    uvicorn.run("main:app", host="0.0.0.0", port=8081, reload=True)
