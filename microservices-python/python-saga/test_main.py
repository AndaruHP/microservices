import pytest
from httpx import AsyncClient, ASGITransport
from main import app


@pytest.mark.asyncio
async def test_health():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/health")
        assert response.status_code == 200
        assert response.json() == {"status": "ok"}


@pytest.mark.asyncio
async def test_create_order():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.post(
            "/orders",
            json={
                "customer_id": "cust-001",
                "product_id": "prod-100",
                "quantity": 3,
                "total_amount": 29.97,
            },
        )
        assert response.status_code == 200
        data = response.json()
        assert data["customer_id"] == "cust-001"
        assert data["status"] == "completed"


@pytest.mark.asyncio
async def test_create_order_invalid_quantity():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.post(
            "/orders",
            json={
                "customer_id": "cust-001",
                "product_id": "prod-100",
                "quantity": -1,
                "total_amount": 29.97,
            },
        )
        assert response.status_code == 200
        data = response.json()
        assert data["status"] == "compensated"


@pytest.mark.asyncio
async def test_get_order_not_found():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/orders/nonexistent")
        assert response.status_code == 404


@pytest.mark.asyncio
async def test_get_order():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        create_resp = await client.post(
            "/orders",
            json={
                "customer_id": "cust-002",
                "product_id": "prod-200",
                "quantity": 1,
                "total_amount": 19.99,
            },
        )
        order_id = create_resp.json()["id"]

        response = await client.get(f"/orders/{order_id}")
        assert response.status_code == 200
        assert response.json()["customer_id"] == "cust-002"
