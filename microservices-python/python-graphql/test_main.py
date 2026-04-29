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
async def test_query_books():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.post(
            "/graphql",
            json={"query": "{ books { id title price } }"},
        )
        assert response.status_code == 200
        data = response.json()
        assert "data" in data
        assert len(data["data"]["books"]) == 3


@pytest.mark.asyncio
async def test_query_single_book():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.post(
            "/graphql",
            json={"query": '{ book(id: "1") { id title } }'},
        )
        assert response.status_code == 200
        data = response.json()
        assert data["data"]["book"]["title"] == "FastAPI in Action"


@pytest.mark.asyncio
async def test_query_authors():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.post(
            "/graphql",
            json={"query": "{ authors { id name country } }"},
        )
        assert response.status_code == 200
        data = response.json()
        assert len(data["data"]["authors"]) == 2


@pytest.mark.asyncio
async def test_mutation_create_book():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.post(
            "/graphql",
            json={
                "query": 'mutation { createBook(input: { title: "Test", authorId: 1, authorName: "Test", price: 9.99 }) { id title } }'
            },
        )
        assert response.status_code == 200
        data = response.json()
        assert data["data"]["createBook"]["title"] == "Test"


@pytest.mark.asyncio
async def test_mutation_delete_book():
    transport = ASGITransport(app=app)
    async with AsyncClient(transport=transport, base_url="http://test") as client:
        response = await client.post(
            "/graphql",
            json={"query": 'mutation { deleteBook(id: "1") }'},
        )
        assert response.status_code == 200
        data = response.json()
        assert data["data"]["deleteBook"] is True
