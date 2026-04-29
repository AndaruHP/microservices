import time
import logging
import redis
from redis_config import get_redis

logger = logging.getLogger(__name__)


class RateLimiter:
    def __init__(self, max_requests: int = 10, window_seconds: int = 60):
        self.redis = get_redis()
        self.max_requests = max_requests
        self.window_seconds = window_seconds

    def is_allowed(self, client_id: str) -> bool:
        key = f"rate:{client_id}"
        now = time.time()
        try:
            pipe = self.redis.pipeline()
            pipe.zremrangebyscore(key, 0, now - self.window_seconds)
            pipe.zadd(key, {str(now): now})
            pipe.zcard(key)
            pipe.expire(key, self.window_seconds)
            results = pipe.execute()
            request_count = results[2]
            allowed = request_count <= self.max_requests
            if not allowed:
                logger.warning(f"Rate limit exceeded for {client_id}: {request_count}/{self.max_requests}")
            return allowed
        except redis.RedisError as e:
            logger.error(f"Rate limiter error: {e}")
            return True

    def get_remaining(self, client_id: str) -> int:
        key = f"rate:{client_id}"
        now = time.time()
        try:
            self.redis.zremrangebyscore(key, 0, now - self.window_seconds)
            count = self.redis.zcard(key)
            return max(0, self.max_requests - count)
        except redis.RedisError:
            return 0


rate_limiter = RateLimiter()
