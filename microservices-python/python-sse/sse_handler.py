import json
import asyncio
import logging
from fastapi import FastAPI
from sse_starlette.sse import EventSourceResponse
from models import EventType, EventModel

logger = logging.getLogger(__name__)


def format_sse(event: EventModel) -> dict:
    return {
        "event": event.type.value,
        "data": json.dumps({
            "id": event.id,
            "type": event.type.value,
            "message": event.message,
            "timestamp": event.timestamp.isoformat(),
            "data": event.data,
        }),
        "id": str(event.id),
    }


async def event_stream(event_type: EventType = None):
    from event_service import event_service
    queue = event_service.subscribe(event_type)
    try:
        while True:
            event = await queue.get()
            yield format_sse(event)
    except asyncio.CancelledError:
        logger.info("Client disconnected from SSE stream")
    finally:
        event_service.unsubscribe(queue, event_type)
