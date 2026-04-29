import logging
from fastapi import FastAPI
from product_handler import router as product_router
import repository

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s"
)

app = FastAPI(
    title="Python Testcontainers Service",
    description="FastAPI service with containerized integration tests",
    version="1.0.0"
)

repository.init_db()

app.include_router(product_router)


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8093, reload=True)
