import json
import logging
import redis
from redis_config import get_redis

logger = logging.getLogger(__name__)


class PubSubService:
    def __init__(self):
        self.redis = get_redis()
        self.pubsub = self.redis.pubsub()

    def publish(self, channel: str, message: dict) -> bool:
        try:
            data = json.dumps(message)
            self.redis.publish(channel, data)
            logger.info(f"Published to {channel}: {message}")
            return True
        except redis.RedisError as e:
            logger.error(f"Publish error: {e}")
            return False

    def subscribe(self, channels: list[str]):
        try:
            self.pubsub.subscribe(*channels)
            logger.info(f"Subscribed to: {channels}")
            return self.pubsub.listen()
        except redis.RedisError as e:
            logger.error(f"Subscribe error: {e}")
            return []

    def unsubscribe(self):
        try:
            self.pubsub.unsubscribe()
            logger.info("Unsubscribed from all channels")
        except redis.RedisError as e:
            logger.error(f"Unsubscribe error: {e}")


pubsub_service = PubSubService()
