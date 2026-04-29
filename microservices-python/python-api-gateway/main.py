import logging
from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from gateway import proxy_request

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)

app = FastAPI(
    title="Python API Gateway",
    description="FastAPI API Gateway with dynamic routing, rate limiting, and circuit breaker",
    version="1.0.0",
)


@app.api_route("/api/{path:path}", methods=["GET", "POST", "PUT", "DELETE", "PATCH"])
async def api_gateway(request: Request, path: str):
    return await proxy_request(request)


@app.get("/health")
async def health():
    return {"status": "ok", "service": "api-gateway"}


@app.get("/services")
async def list_services():
    from config import DEFAULT_CONFIG
    return {
        "services": [
            {"name": s.name, "base_url": s.base_url, "routes": s.routes}
            for s in DEFAULT_CONFIG.services
        ]
    }


@app.exception_handler(Exception)
async def global_exception_handler(request: Request, exc: Exception):
    logger.error(f"Unhandled exception: {exc}")
    return JSONResponse(status_code=500, content={"detail": "Internal server error"})


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8080, reload=True)
