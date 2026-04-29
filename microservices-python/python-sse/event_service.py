import asyncio
import logging
from typing import Dict, Set
from models import EventType, EventModel, create_event

logger = logging.getLogger(__name__)


class EventService:
    def __init__(self):
        self._subscribers: Dict[EventType, Set[asyncio.Queue]] = {}
        self._all_subscribers: Set[asyncio.Queue] = set()
        self._event_count = 0
        self._running = True

    async def start_producer(self):
        """Simulate real-time events for demo purposes."""
        event_types = [EventType.ORDER, EventType.PAYMENT, EventType.NOTIFICATION, EventType.SYSTEM]
        messages = [
            "New order received",
            "Payment processed",
            "User notification sent",
            "System health check passed",
            "Order shipped",
            "Payment refunded",
        ]
        idx = 0
        while self._running:
            event_type = event_types[idx % len(event_types)]
            message = messages[idx % len(messages)]
            event = create_event(event_type, message, {"index": idx})
            await self.publish(event)
            idx += 1
            await asyncio.sleep(2)

    async def publish(self, event: EventModel):
        self._event_count += 1
        queue = asyncio.Queue(maxsize=100)
        await queue.put(event)

        subscribers = self._subscribers.get(event.type, set()).copy()
        for q in subscribers:
            try:
                q.put_nowait(event)
            except asyncio.QueueFull:
                logger.warning("Backpressure: subscriber queue full, dropping event")

        for q in self._all_subscribers.copy():
            try:
                q.put_nowait(event)
            except asyncio.QueueFull:
                logger.warning("Backpressure: all-subscriber queue full, dropping event")

    def subscribe(self, event_type: EventType = None) -> asyncio.Queue:
        queue = asyncio.Queue(maxsize=100)
        if event_type:
            if event_type not in self._subscribers:
                self._subscribers[event_type] = set()
            self._subscribers[event_type].add(queue)
        else:
            self._all_subscribers.add(queue)
        return queue

    def unsubscribe(self, queue: asyncio.Queue, event_type: EventType = None):
        if event_type and event_type in self._subscribers:
            self._subscribers[event_type].discard(queue)
        else:
            self._all_subscribers.discard(queue)

    @property
    def event_count(self) -> int:
        return self._event_count

    def stop(self):
        self._running = False


event_service = EventService()
