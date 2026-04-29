import logging
from fastapi import FastAPI, HTTPException
from models import DataValue, Notification, LockRequest, RateLimitResponse
from redis_config import check_connection
from lock_service import lock_service
from rate_limiter import rate_limiter
from cache_service import cache_service
from pubsub import pubsub_service

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Redis Advanced Microservice", version="1.0.0")


@app.on_event("startup")
async def startup():
    check_connection()


@app.get("/data/{key}")
async def get_data(key: str):
    cached = cache_service.get(key)
    if cached is not None:
        return {"source": "cache", "value": cached}
    from redis_config import get_redis
    value = get_redis().get(key)
    if value is None:
        raise HTTPException(status_code=404, detail="Key not found")
    cache_service.set(key, value)
    return {"source": "redis", "value": value}


@app.post("/data/{key}", status_code=201)
async def set_data(key: str, data: DataValue):
    from redis_config import get_redis
    get_redis().set(key, str(data.value))
    cache_service.set(key, data.value)
    return {"message": "Data stored", "key": key}


@app.delete("/data/{key}")
async def delete_data(key: str):
    from redis_config import get_redis
    result = get_redis().delete(key)
    cache_service.delete(key)
    if not result:
        raise HTTPException(status_code=404, detail="Key not found")
    return {"message": "Data deleted", "key": key}


@app.post("/data/notify")
async def notify(notification: Notification):
    success = pubsub_service.publish(notification.channel, notification.message)
    if not success:
        raise HTTPException(status_code=500, detail="Failed to publish notification")
    return {"message": "Notification sent", "channel": notification.channel}


@app.get("/rate-limit/{client_id}", response_model=RateLimitResponse)
async def check_rate_limit(client_id: str):
    allowed = rate_limiter.is_allowed(client_id)
    remaining = rate_limiter.get_remaining(client_id)
    return RateLimitResponse(client_id=client_id, allowed=allowed, remaining=remaining)


@app.post("/locks/acquire/{lock_key}")
async def acquire_lock(lock_key: str, request: LockRequest = LockRequest()):
    lock_id = lock_service.acquire_lock(lock_key, request.ttl)
    if lock_id is None:
        raise HTTPException(status_code=409, detail="Lock already held")
    return {"message": "Lock acquired", "lock_key": lock_key, "lock_id": lock_id}


@app.post("/locks/execute/{lock_key}")
async def execute_with_lock(lock_key: str, request: LockRequest):
    if not request.lock_id:
        raise HTTPException(status_code=400, detail="lock_id required")
    released = lock_service.release_lock(lock_key, request.lock_id)
    if not released:
        raise HTTPException(status_code=409, detail="Lock release failed")
    return {"message": "Lock released", "lock_key": lock_key}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8088, reload=True)
