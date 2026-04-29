import logging
from fastapi import FastAPI, Query, HTTPException
from fastapi.responses import StreamingResponse
import json
from models import UserCreate, UserUpdate, UserResponse, BulkUsers
from user_service import user_service
from repository import init_pool, close_pool

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Reactive Microservice", version="1.0.0")


@app.on_event("startup")
async def startup():
    await init_pool()


@app.on_event("shutdown")
async def shutdown():
    await close_pool()


@app.post("/users", response_model=UserResponse, status_code=201)
async def create_user(user: UserCreate):
    return await user_service.create_user(user)


@app.get("/users", response_model=list[UserResponse])
async def list_users():
    results = []
    async for user in user_service.stream_users():
        results.append(user)
    return results


@app.put("/users/{user_id}", response_model=UserResponse)
async def update_user(user_id: int, user: UserUpdate):
    return await user_service.update_user(user_id, user)


@app.delete("/users/{user_id}")
async def delete_user(user_id: int):
    return await user_service.delete_user(user_id)


@app.get("/users/search", response_model=list[UserResponse])
async def search_users(q: str = Query(..., min_length=1)):
    return await user_service.search_users(q)


@app.get("/users/stream")
async def stream_users():
    async def generate():
        async for user in user_service.stream_users():
            yield json.dumps(user.model_dump()) + "\n"

    return StreamingResponse(generate(), media_type="application/x-ndjson")


@app.get("/users/count")
async def count_users():
    count = await user_service.count_users()
    return {"count": count}


@app.post("/users/bulk", response_model=list[UserResponse], status_code=201)
async def bulk_create_users(bulk: BulkUsers):
    return await user_service.bulk_create(bulk.users)


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8090, reload=True)
