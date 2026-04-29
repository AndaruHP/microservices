import logging
from typing import List, Dict, Any
from models import DomainEvent
from event_store import event_store

logger = logging.getLogger(__name__)


class ProductAggregate:
    def __init__(self, aggregate_id: str):
        self.id = aggregate_id
        self.name: str = ""
        self.price: float = 0.0
        self.quantity: int = 0
        self.version: int = 0

    @classmethod
    def load_from_history(cls, aggregate_id: str, history: List[DomainEvent]) -> "ProductAggregate":
        aggregate = cls(aggregate_id)
        for event in history:
            aggregate.apply_event(event)
        return aggregate

    def apply_event(self, event: DomainEvent) -> None:
        self.version = event.version
        match event.event_type:
            case "ProductCreated":
                self.name = event.data["name"]
                self.price = event.data["price"]
                self.quantity = event.data["quantity"]
            case "ProductUpdated":
                if "name" in event.data:
                    self.name = event.data["name"]
                if "price" in event.data:
                    self.price = event.data["price"]
                if "quantity" in event.data:
                    self.quantity = event.data["quantity"]
            case "ProductDeleted":
                self.name = ""
                self.price = 0.0
                self.quantity = 0
            case _:
                logger.warning(f"Unknown event type: {event.event_type}")

    def create(self, name: str, price: float, quantity: int) -> DomainEvent:
        self.version += 1
        event = DomainEvent(
            aggregate_id=self.id,
            event_type="ProductCreated",
            data={"name": name, "price": price, "quantity": quantity},
            version=self.version,
        )
        self.apply_event(event)
        event_store.append(event)
        return event

    def update(self, updates: Dict[str, Any]) -> DomainEvent:
        self.version += 1
        event = DomainEvent(
            aggregate_id=self.id,
            event_type="ProductUpdated",
            data=updates,
            version=self.version,
        )
        self.apply_event(event)
        event_store.append(event)
        return event

    def delete(self) -> DomainEvent:
        self.version += 1
        event = DomainEvent(
            aggregate_id=self.id,
            event_type="ProductDeleted",
            data={},
            version=self.version,
        )
        self.apply_event(event)
        event_store.append(event)
        return event
