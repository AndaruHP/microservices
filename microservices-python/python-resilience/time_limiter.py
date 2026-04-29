import asyncio
import logging

logger = logging.getLogger(__name__)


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
