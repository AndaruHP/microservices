import asyncio
import logging
import time

logger = logging.getLogger(__name__)


class RetryPolicy:
    def __init__(self, max_retries: int = 3, delay: float = 1.0, backoff: float = 2.0):
        self.max_retries = max_retries
        self.delay = delay
        self.backoff = backoff

    async def execute(self, func):
        current_delay = self.delay
        last_exception = None
        for attempt in range(self.max_retries + 1):
            try:
                return await func()
            except Exception as e:
                last_exception = e
                logger.warning(f"Retry attempt {attempt + 1}/{self.max_retries}: {e}")
                if attempt < self.max_retries:
                    await asyncio.sleep(current_delay)
                    current_delay *= self.backoff
        logger.error(f"All {self.max_retries} retries exhausted")
        raise last_exception


retry_policy = RetryPolicy()


class TimeLimiter:
    def __init__(self, timeout: float = 5.0):
        self.timeout = timeout

    async def execute(self, func):
        try:
            result = await asyncio.wait_for(func(), timeout=self.timeout)
            return result
        except asyncio.TimeoutError:
            logger.error(f"Operation timed out after {self.timeout}s")
            from fastapi import HTTPException
            raise HTTPException(status_code=504, detail=f"Operation timed out after {self.timeout}s")


time_limiter = TimeLimiter()
