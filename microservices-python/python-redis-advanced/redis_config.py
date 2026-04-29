import redis
import logging

logger = logging.getLogger(__name__)

redis_client = redis.Redis(
    host="localhost",
    port=6379,
    db=0,
    decode_responses=True,
    socket_connect_timeout=5,
)


def get_redis():
    return redis_client


def check_connection():
    try:
        redis_client.ping()
        logger.info("Redis connection established")
        return True
    except redis.ConnectionError:
        logger.error("Redis connection failed")
        return False
