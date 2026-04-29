import json
import logging
import uuid
from kafka import KafkaProducer

logger = logging.getLogger(__name__)

producer = None


def get_producer() -> KafkaProducer:
    global producer
    if producer is None:
        producer = KafkaProducer(
            bootstrap_servers="localhost:9092",
            value_serializer=lambda v: json.dumps(v).encode("utf-8"),
            api_version=(2, 6, 0),
        )
    return producer


def send_order(item: str) -> dict:
    order_id = str(uuid.uuid4())
    message = {"order_id": order_id, "item": item, "status": "created"}

    p = get_producer()
    future = p.send("order-events", value=message)
    record_metadata = future.get(timeout=10)

    logger.info(
        "Order sent to topic=%s partition=%s offset=%s",
        record_metadata.topic,
        record_metadata.partition,
        record_metadata.offset,
    )
    return message
