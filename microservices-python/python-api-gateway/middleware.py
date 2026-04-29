import time
import logging
from config import GatewayConfig, DEFAULT_CONFIG

logger = logging.getLogger(__name__)


class RateLimiter:
    def __init__(self, config: GatewayConfig = None):
        self.config = config or DEFAULT_CONFIG
        self._requests: dict[str, list[float]] = {}

    def is_allowed(self, client_ip: str) -> bool:
        now = time.time()
        if client_ip not in self._requests:
            self._requests[client_ip] = []

        window_start = now - self.config.rate_limit.period
        self._requests[client_ip] = [
            t for t in self._requests[client_ip] if t > window_start
        ]

        if len(self._requests[client_ip]) >= self.config.rate_limit.requests:
            logger.warning(f"Rate limit exceeded for {client_ip}")
            return False

        self._requests[client_ip].append(now)
        return True


class CircuitBreaker:
    def __init__(self, config: GatewayConfig = None):
        self.config = config or DEFAULT_CONFIG
        self._failure_counts: dict[str, int] = {}
        self._last_failure_time: dict[str, float] = {}
        self._state: dict[str, str] = {}

    def get_state(self, service_name: str) -> str:
        if service_name not in self._state:
            self._state[service_name] = "closed"

        if self._state[service_name] == "open":
            elapsed = time.time() - self._last_failure_time.get(service_name, 0)
            if elapsed > self.config.circuit_breaker.recovery_timeout:
                self._state[service_name] = "half-open"
                logger.info(f"Circuit breaker half-open for {service_name}")

        return self._state[service_name]

    def record_success(self, service_name: str):
        self._failure_counts[service_name] = 0
        self._state[service_name] = "closed"

    def record_failure(self, service_name: str):
        self._failure_counts[service_name] = self._failure_counts.get(service_name, 0) + 1
        self._last_failure_time[service_name] = time.time()

        if self._failure_counts[service_name] >= self.config.circuit_breaker.failure_threshold:
            self._state[service_name] = "open"
            logger.warning(f"Circuit breaker OPEN for {service_name}")
