import time
import logging

logger = logging.getLogger(__name__)


class RateLimiter:
    def __init__(self, max_calls: int = 10, window_seconds: int = 60):
        self.max_calls = max_calls
        self.window_seconds = window_seconds
        self.calls: list[float] = []

    def is_allowed(self) -> bool:
        now = time.time()
        self.calls = [t for t in self.calls if t > now - self.window_seconds]
        if len(self.calls) >= self.max_calls:
            logger.warning(f"Rate limit exceeded: {len(self.calls)}/{self.max_calls}")
            return False
        self.calls.append(now)
        return True

    def get_stats(self):
        now = time.time()
        self.calls = [t for t in self.calls if t > now - self.window_seconds]
        return {
            "max_calls": self.max_calls,
            "current_calls": len(self.calls),
            "remaining": self.max_calls - len(self.calls),
            "window_seconds": self.window_seconds,
        }


rate_limiter = RateLimiter()
