import pybreaker
import logging
import time

logger = logging.getLogger(__name__)

circuit_breaker = pybreaker.CircuitBreaker(
    fail_max=3,
    reset_timeout=10,
    name="external-service",
)


def call_with_circuit_breaker(func):
    try:
        return circuit_breaker.call(func)
    except pybreaker.CircuitBreakerError:
        logger.warning("Circuit breaker is open - service unavailable")
        from fastapi import HTTPException
        raise HTTPException(status_code=503, detail="Service unavailable (circuit breaker open)")


def get_circuit_state():
    return {
        "state": circuit_breaker.current_state,
        "failures": circuit_breaker.fail_counter,
        "name": circuit_breaker.name,
    }
