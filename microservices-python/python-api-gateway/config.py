from pydantic import BaseModel
from typing import Optional


class ServiceConfig(BaseModel):
    name: str
    base_url: str
    routes: list[str]


class RateLimitConfig(BaseModel):
    requests: int = 10
    period: int = 60


class CircuitBreakerConfig(BaseModel):
    failure_threshold: int = 5
    recovery_timeout: int = 30


class GatewayConfig(BaseModel):
    services: list[ServiceConfig]
    rate_limit: RateLimitConfig
    circuit_breaker: CircuitBreakerConfig


DEFAULT_CONFIG = GatewayConfig(
    services=[
        ServiceConfig(
            name="orders",
            base_url="http://localhost:8081",
            routes=["/api/orders"],
        ),
        ServiceConfig(
            name="users",
            base_url="http://localhost:8082",
            routes=["/api/users"],
        ),
        ServiceConfig(
            name="products",
            base_url="http://localhost:8083",
            routes=["/api/products"],
        ),
    ],
    rate_limit=RateLimitConfig(),
    circuit_breaker=CircuitBreakerConfig(),
)
