import pytest
from httpx import AsyncClient, ASGITransport
from main import app


@pytest.mark.asyncio
async def test_health():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/health")
        assert response.status_code == 200
        data = response.json()
        assert data["status"] == "ok"
        assert data["service"] == "api-gateway"


@pytest.mark.asyncio
async def test_list_services():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/services")
        assert response.status_code == 200
        data = response.json()
        assert len(data["services"]) == 3
        names = [s["name"] for s in data["services"]]
        assert "orders" in names
        assert "users" in names
        assert "products" in names


@pytest.mark.asyncio
async def test_proxy_not_found():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/api/unknown")
        assert response.status_code == 404


@pytest.mark.asyncio
async def test_proxy_orders():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/api/orders")
        assert response.status_code in [200, 502]


@pytest.mark.asyncio
async def test_proxy_users():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/api/users")
        assert response.status_code in [200, 502]


@pytest.mark.asyncio
async def test_proxy_products():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/api/products")
        assert response.status_code in [200, 502]
