import logging
from fastapi import Request, HTTPException
from fastapi.responses import JSONResponse, Response
import httpx
from config import GatewayConfig, DEFAULT_CONFIG
from middleware import RateLimiter, CircuitBreaker

logger = logging.getLogger(__name__)

rate_limiter = RateLimiter()
circuit_breaker = CircuitBreaker()


async def resolve_service(path: str, config: GatewayConfig = None):
    cfg = config or DEFAULT_CONFIG
    for service in cfg.services:
        for route in service.routes:
            if path.startswith(route):
                return service
    return None


async def proxy_request(request: Request, config: GatewayConfig = None):
    client_ip = request.client.host if request.client else "unknown"

    if not rate_limiter.is_allowed(client_ip):
        raise HTTPException(status_code=429, detail="Rate limit exceeded")

    service = await resolve_service(request.url.path, config)
    if not service:
        raise HTTPException(status_code=404, detail="Service not found")

    state = circuit_breaker.get_state(service.name)
    if state == "open":
        raise HTTPException(status_code=503, detail=f"Service {service.name} unavailable (circuit open)")

    target_url = str(request.url).replace(
        f"{request.url.scheme}://{request.url.host}:{request.url.port}",
        service.base_url,
    )

    try:
        async with httpx.AsyncClient(timeout=10.0) as client:
            body = await request.body()
            headers = dict(request.headers)
            headers.pop("host", None)

            response = await client.request(
                method=request.method,
                url=target_url,
                headers=headers,
                content=body,
                params=dict(request.query_params),
            )

            circuit_breaker.record_success(service.name)

            return Response(
                content=response.content,
                status_code=response.status_code,
                headers=dict(response.headers),
            )

    except httpx.RequestError as e:
        circuit_breaker.record_failure(service.name)
        logger.error(f"Proxy error for {service.name}: {e}")
        raise HTTPException(status_code=502, detail=f"Upstream error: {str(e)}")
