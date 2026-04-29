import json
import logging
import redis
from redis_config import get_redis

logger = logging.getLogger(__name__)


class CacheService:
    def __init__(self, default_ttl: int = 300):
        self.redis = get_redis()
        self.default_ttl = default_ttl

    def get(self, key: str):
        try:
            value = self.redis.get(f"cache:{key}")
            if value:
                logger.debug(f"Cache hit: {key}")
                return json.loads(value)
            logger.debug(f"Cache miss: {key}")
            return None
        except redis.RedisError as e:
            logger.error(f"Cache get error: {e}")
            return None

    def set(self, key: str, value: any, ttl: int | None = None):
        try:
            ttl = ttl or self.default_ttl
            self.redis.setex(f"cache:{key}", ttl, json.dumps(value))
            logger.debug(f"Cache set: {key} (ttl={ttl}s)")
        except redis.RedisError as e:
            logger.error(f"Cache set error: {e}")

    def delete(self, key: str) -> bool:
        try:
            result = self.redis.delete(f"cache:{key}")
            logger.debug(f"Cache delete: {key} (removed={result})")
            return bool(result)
        except redis.RedisError as e:
            logger.error(f"Cache delete error: {e}")
            return False


cache_service = CacheService()
