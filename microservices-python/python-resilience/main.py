import asyncio
import logging
from fastapi import FastAPI, HTTPException
from circuit_breaker import call_with_circuit_breaker, get_circuit_state, circuit_breaker
from bulkhead import bulkhead
from rate_limiter import rate_limiter
from retry import retry_policy, time_limiter
from external_service import external_service_call, enable_failure, disable_failure, get_call_count

logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s [%(levelname)s] %(name)s: %(message)s",
)
logger = logging.getLogger(__name__)

app = FastAPI(title="Resilience Patterns Microservice", version="1.0.0")


@app.post("/resilience/circuit-breaker")
async def test_circuit_breaker():
    def call():
        result = asyncio.run(external_service_call())
        return result

    result = call_with_circuit_breaker(call)
    return {"pattern": "circuit-breaker", "result": result}


@app.post("/resilience/bulkhead")
async def test_bulkhead():
    async def task():
        await asyncio.sleep(0.5)
        return {"status": "completed"}

    result = await bulkhead.execute(task)
    return {"pattern": "bulkhead", "result": result, "stats": bulkhead.get_stats()}


@app.post("/resilience/rate-limiter")
async def test_rate_limiter():
    if not rate_limiter.is_allowed():
        raise HTTPException(status_code=429, detail="Rate limit exceeded")
    return {"pattern": "rate-limiter", "stats": rate_limiter.get_stats()}


@app.post("/resilience/time-limiter")
async def test_time_limiter():
    async def slow_task():
        await asyncio.sleep(10)
        return {"status": "done"}

    result = await time_limiter.execute(slow_task)
    return {"pattern": "time-limiter", "result": result}


@app.post("/resilience/external-service/fail")
async def enable_fail_mode():
    enable_failure()
    circuit_breaker.reset()
    return {"message": "Failure mode enabled"}


@app.post("/resilience/external-service/recover")
async def recover():
    disable_failure()
    circuit_breaker.reset()
    return {"message": "Service recovered"}


@app.get("/resilience/external-service/count")
async def get_count():
    return {"call_count": get_call_count(), "circuit": get_circuit_state()}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8089, reload=True)
