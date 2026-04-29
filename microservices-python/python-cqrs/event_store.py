import logging
from typing import List
from models import DomainEvent

logger = logging.getLogger(__name__)


class InMemoryEventStore:
    def __init__(self):
        self._events: List[DomainEvent] = []

    def append(self, event: DomainEvent) -> None:
        self._events.append(event)
        logger.info(f"Event stored: {event.event_type} for aggregate {event.aggregate_id}")

    def get_events(self, aggregate_id: str) -> List[DomainEvent]:
        return [e for e in self._events if e.aggregate_id == aggregate_id]

    def get_all_events(self) -> List[DomainEvent]:
        return list(self._events)


event_store = InMemoryEventStore()
