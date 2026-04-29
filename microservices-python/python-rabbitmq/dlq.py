import json
import logging

import pika

from config import DLX_QUEUE

logger = logging.getLogger(__name__)


def start_dlq_consumer():
    credentials = pika.PlainCredentials("guest", "guest")
    parameters = pika.ConnectionParameters(host="localhost", port=5672, credentials=credentials)
    connection = pika.BlockingConnection(parameters)
    channel = connection.channel()

    def callback(ch, method, properties, body):
        message = json.loads(body.decode("utf-8"))
        logger.warning("DLQ message: message_id=%s content=%s", message.get("message_id"), message.get("content"))
        ch.basic_ack(delivery_tag=method.delivery_tag)

    channel.basic_consume(queue=DLX_QUEUE, on_callback=callback)
    logger.info("Started DLQ consumer on %s...", DLX_QUEUE)
    channel.start_consuming()
