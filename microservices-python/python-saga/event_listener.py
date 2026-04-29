import logging
import json
from repository import Repository
from outbox_service import OutboxService

logger = logging.getLogger(__name__)


class EventListener:
    def __init__(self, repository: Repository, outbox_service: OutboxService):
        self.repository = repository
        self.outbox_service = outbox_service

    async def publish_pending_events(self):
        pending = await self.outbox_service.get_pending_events()
        for event in pending:
            try:
                message = json.dumps({
                    "event_type": event.event_type,
                    "aggregate_id": event.aggregate_id,
                    "payload": event.payload,
                })
                logger.info(f"Publishing event: {event.event_type} -> {message}")
                await self.outbox_service.mark_sent(event.id)
            except Exception as e:
                logger.error(f"Failed to publish event {event.id}: {e}")
