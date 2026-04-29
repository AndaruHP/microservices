import asyncio
import logging
from contextlib import asynccontextmanager
from fastapi import FastAPI, Query
from sse_starlette.sse import EventSourceResponse
from models import EventType
from sse_handler import event_stream
from event_service import event_service

logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)


@asynccontextmanager
async def lifespan(app: FastAPI):
    producer_task = asyncio.create_task(event_service.start_producer())
    logger.info("Event producer started")
    yield
    event_service.stop()
    producer_task.cancel()
    logger.info("Event producer stopped")

app = FastAPI(
    title="Python SSE Service",
    description="FastAPI Server-Sent Events microservice with real-time event feed",
    version="1.0.0",
    lifespan=lifespan,
)


@app.get("/stream/events")
async def stream_all_events():
    """Stream all events in real-time via SSE."""
    return EventSourceResponse(event_stream())


@app.get("/stream/events/{event_type}")
async def stream_events_by_type(event_type: str):
    """Stream events filtered by type via SSE."""
    try:
        et = EventType(event_type)
    except ValueError:
        from fastapi import HTTPException
        raise HTTPException(status_code=400, detail=f"Invalid event type: {event_type}")
    return EventSourceResponse(event_stream(et))


@app.get("/events")
async def get_events():
    """Get current event count and available types."""
    return {
        "event_count": event_service.event_count,
        "types": [t.value for t in EventType],
    }


@app.get("/events/count")
async def get_event_count():
    """Get total number of events produced."""
    return {"count": event_service.event_count}


@app.get("/health")
async def health():
    return {"status": "ok"}


if __name__ == "__main__":
    import uvicorn
    uvicorn.run("main:app", host="0.0.0.0", port=8085, reload=True)
