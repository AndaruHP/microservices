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
async def test_get_events():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/events")
        assert response.status_code == 200
        data = response.json()
        assert "event_count" in data
        assert "types" in data


@pytest.mark.asyncio
async def test_get_event_count():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/events/count")
        assert response.status_code == 200
        data = response.json()
        assert "count" in data


@pytest.mark.asyncio
async def test_stream_events():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        async with client.stream("GET", "/stream/events") as response:
            assert response.status_code == 200
            assert "text/event-stream" in response.headers["content-type"]


@pytest.mark.asyncio
async def test_stream_events_by_type():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        async with client.stream("GET", "/stream/events/order") as response:
            assert response.status_code == 200
            assert "text/event-stream" in response.headers["content-type"]


@pytest.mark.asyncio
async def test_stream_invalid_type():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.get("/stream/events/invalid")
        assert response.status_code == 400
