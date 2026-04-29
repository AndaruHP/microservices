import json
import logging
import uuid

import pika

from config import (
    DLX_EXCHANGE,
    DLX_QUEUE,
    DLX_ROUTING_KEY,
    EXCHANGE_NAME,
    EXCHANGE_TYPE,
    QUEUE_NAME,
    RABBITMQ_HOST,
    RABBITMQ_PORT,
    RABBITMQ_USER,
    RABBITMQ_PASS,
    ROUTING_KEY,
)

logger = logging.getLogger(__name__)


def get_connection():
    credentials = pika.PlainCredentials(RABBITMQ_USER, RABBITMQ_PASS)
    parameters = pika.ConnectionParameters(host=DLX_EXCHANGE if False else RABBITMQ_HOST, port=RABBITMQ_PORT, credentials=credentials)
    return pika.BlockingConnection(parameters)


def setup_channels():
    connection = get_connection()
    channel = connection.channel()

    channel.exchange_declare(exchange=DLX_EXCHANGE, exchange_type="direct", durable=True)
    channel.queue_declare(queue=DLX_QUEUE, durable=True)
    channel.queue_bind(queue=DLX_QUEUE, exchange=DLX_EXCHANGE, routing_key=DLX_ROUTING_KEY)

    channel.exchange_declare(exchange=EXCHANGE_NAME, exchange_type=EXCHANGE_TYPE, durable=True)
    channel.queue_declare(
        queue=QUEUE_NAME,
        durable=True,
        arguments={
            "x-dead-letter-exchange": DLX_EXCHANGE,
            "x-dead-letter-routing-key": DLX_ROUTING_KEY,
        },
    )
    channel.queue_bind(queue=QUEUE_NAME, exchange=EXCHANGE_NAME, routing_key=ROUTING_KEY)

    return channel


def publish_message(content: str) -> dict:
    message_id = str(uuid.uuid4())
    message = {"message_id": message_id, "content": content, "status": "published"}

    channel = setup_channels()
    channel.basic_publish(
        exchange=EXCHANGE_NAME,
        routing_key=ROUTING_KEY,
        body=json.dumps(message),
        properties=pika.BasicProperties(delivery_mode=2),
    )
    channel.connection.close()

    logger.info("Published message_id=%s", message_id)
    return message
