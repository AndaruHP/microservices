import json
import logging
from kafka import KafkaConsumer

logger = logging.getLogger(__name__)

consumer = None


def get_consumer() -> KafkaConsumer:
    global consumer
    if consumer is None:
        consumer = KafkaConsumer(
            "order-events",
            bootstrap_servers="localhost:9092",
            group_id="order-service-group",
            auto_offset_reset="earliest",
            enable_auto_commit=True,
            value_deserializer=lambda m: json.loads(m.decode("utf-8")),
            api_version=(2, 6, 0),
        )
    return consumer


def start_consuming():
    logger.info("Starting Kafka consumer for order-events...")
    c = get_consumer()
    for message in c:
        order = message.value
        logger.info(
            "Consumed order_id=%s item=%s status=%s",
            order.get("order_id"),
            order.get("item"),
            order.get("status"),
        )
