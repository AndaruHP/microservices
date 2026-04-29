import asyncio
import logging
from asyncio import Semaphore

logger = logging.getLogger(__name__)


class Bulkhead:
    def __init__(self, max_concurrent: int = 5):
        self.semaphore = Semaphore(max_concurrent)
        self.max_concurrent = max_concurrent
        self.active = 0

    async def execute(self, func):
        async with self.semaphore:
            self.active += 1
            logger.info(f"Bulkhead: {self.active}/{self.max_concurrent} active")
            try:
                result = await func()
                return result
            finally:
                self.active -= 1
                logger.info(f"Bulkhead: {self.active}/{self.max_concurrent} active")

    def get_stats(self):
        return {
            "max_concurrent": self.max_concurrent,
            "active": self.active,
            "available": self.max_concurrent - self.active,
        }


bulkhead = Bulkhead(max_concurrent=5)
