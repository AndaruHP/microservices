import time
import uuid
import logging
import redis
from redis_config import get_redis

logger = logging.getLogger(__name__)


class LockService:
    def __init__(self):
        self.redis = get_redis()

    def acquire_lock(self, lock_key: str, ttl: int = 10) -> str | None:
        lock_id = str(uuid.uuid4())
        lock_name = f"lock:{lock_key}"
        try:
            acquired = self.redis.set(lock_name, lock_id, nx=True, ex=ttl)
            if acquired:
                logger.info(f"Lock acquired: {lock_key} with id {lock_id}")
                return lock_id
            logger.warning(f"Lock already held: {lock_key}")
            return None
        except redis.RedisError as e:
            logger.error(f"Lock error: {e}")
            return None

    def release_lock(self, lock_key: str, lock_id: str) -> bool:
        lock_name = f"lock:{lock_key}"
        try:
            current = self.redis.get(lock_name)
            if current == lock_id:
                self.redis.delete(lock_name)
                logger.info(f"Lock released: {lock_key}")
                return True
            logger.warning(f"Lock mismatch: {lock_key}")
            return False
        except redis.RedisError as e:
            logger.error(f"Release lock error: {e}")
            return False


lock_service = LockService()
