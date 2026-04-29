import json
import logging

import pika

from config import EXCHANGE_NAME, QUEUE_NAME, ROUTING_KEY

logger = logging.getLogger(__name__)


def start_consuming():
    credentials = pika.PlainCredentials("guest", "guest")
    parameters = pika.ConnectionParameters(host="localhost", port=5672, credentials=credentials)
    connection = pika.BlockingConnection(parameters)
    channel = connection.channel()

    def callback(ch, method, properties, body):
        message = json.loads(body.decode("utf-8"))
        logger.info("Received message_id=%s content=%s", message.get("message_id"), message.get("content"))
        ch.basic_ack(delivery_tag=method.delivery_tag)

    channel.basic_qos(prefetch_count=1)
    channel.basic_consume(queue=QUEUE_NAME, on_callback=callback)

    logger.info("Started consuming from %s...", QUEUE_NAME)
    channel.start_consuming()
