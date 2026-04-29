import logging
from repository import Repository
from models import Order, OutboxEvent, OrderStatus

logger = logging.getLogger(__name__)


class OutboxService:
    def __init__(self, repository: Repository):
        self.repository = repository

    async def create_outbox_event(self, event_type: str, aggregate_id: str, payload: dict) -> OutboxEvent:
        event = OutboxEvent(
            event_type=event_type,
            aggregate_id=aggregate_id,
            payload=payload,
        )
        await self.repository.save_outbox_event(event)
        logger.info(f"Outbox event created: {event_type} for {aggregate_id}")
        return event

    async def get_pending_events(self) -> list[OutboxEvent]:
        return await self.repository.get_pending_outbox_events()

    async def mark_sent(self, event_id: str):
        await self.repository.mark_outbox_sent(event_id)
