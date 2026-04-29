import logging
from fastapi import FastAPI
from order_handler import router as order_router
import tracing

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s"
)

app = FastAPI(
    title="Python Tracing Service",
    description="FastAPI service with OpenTelemetry distributed tracing",
    version="1.0.0"
)

tracing.setup_tracing(app)

app.include_router(order_router)


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8092, reload=True)
