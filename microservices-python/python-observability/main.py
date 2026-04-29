import logging
from fastapi import FastAPI
from health import router as health_router
from order_handler import router as order_router
import metrics

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s"
)

app = FastAPI(
    title="Python Observability Service",
    description="FastAPI service with Prometheus metrics",
    version="1.0.0"
)

app.include_router(health_router)
app.include_router(order_router)


@app.get("/metrics")
async def metrics_endpoint():
    return await metrics.collect_metrics()


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8091, reload=True)
