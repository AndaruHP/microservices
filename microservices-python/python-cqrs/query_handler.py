import logging
from typing import List
from aggregate import ProductAggregate
from event_store import event_store
from models import ProductResponse

logger = logging.getLogger(__name__)


class QueryHandler:
    @staticmethod
    def get_product(product_id: str) -> ProductResponse:
        history = event_store.get_events(product_id)
        if not history:
            from fastapi import HTTPException
            raise HTTPException(status_code=404, detail="Product not found")
        aggregate = ProductAggregate.load_from_history(product_id, history)
        if aggregate.version == 0:
            from fastapi import HTTPException
            raise HTTPException(status_code=404, detail="Product not found")
        return ProductResponse(
            id=aggregate.id,
            name=aggregate.name,
            price=aggregate.price,
            quantity=aggregate.quantity,
            version=aggregate.version,
        )

    @staticmethod
    def list_products() -> List[ProductResponse]:
        all_events = event_store.get_all_events()
        aggregate_ids = set(e.aggregate_id for e in all_events)
        products = []
        for aid in aggregate_ids:
            history = event_store.get_events(aid)
            aggregate = ProductAggregate.load_from_history(aid, history)
            if aggregate.version > 0 and aggregate.name:
                products.append(
                    ProductResponse(
                        id=aggregate.id,
                        name=aggregate.name,
                        price=aggregate.price,
                        quantity=aggregate.quantity,
                        version=aggregate.version,
                    )
                )
        return products


query_handler = QueryHandler()
