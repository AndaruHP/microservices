import pytest
from unittest.mock import patch, AsyncMock, MagicMock
from fastapi.testclient import TestClient
from main import app


@pytest.fixture
def client():
    mock_pool = MagicMock()

    async def mock_init():
        pass

    async def mock_close():
        pass

    with (
        patch("main.init_pool", mock_init),
        patch("main.close_pool", mock_close),
    ):
        with TestClient(app) as c:
            yield c


def test_create_user(client):
    mock_user = {
        "id": 1,
        "name": "Test",
        "email": "test@example.com",
        "created_at": "2024-01-01T00:00:00",
    }
    with patch("user_service.user_service.create_user", new_callable=AsyncMock) as mock:
        from models import UserResponse
        from datetime import datetime
        mock.return_value = UserResponse(**mock_user)
        resp = client.post("/users", json={"name": "Test", "email": "test@example.com"})
        assert resp.status_code == 201


def test_search_users(client):
    with patch("user_service.user_service.search_users", new_callable=AsyncMock) as mock:
        from models import UserResponse
        from datetime import datetime
        mock.return_value = [
            UserResponse(id=1, name="John", email="john@test.com", created_at=datetime.now())
        ]
        resp = client.get("/users/search?q=john")
        assert resp.status_code == 200
        assert len(resp.json()) == 1


def test_count_users(client):
    with patch("user_service.user_service.count_users", new_callable=AsyncMock) as mock:
        mock.return_value = 5
        resp = client.get("/users/count")
        assert resp.status_code == 200
        assert resp.json()["count"] == 5


def test_bulk_create(client):
    with patch("user_service.user_service.bulk_create", new_callable=AsyncMock) as mock:
        from models import UserResponse
        from datetime import datetime
        mock.return_value = [
            UserResponse(id=i, name=f"User{i}", email=f"user{i}@test.com", created_at=datetime.now())
            for i in range(1, 3)
        ]
        resp = client.post(
            "/users/bulk",
            json={"users": [
                {"name": "A", "email": "a@test.com"},
                {"name": "B", "email": "b@test.com"},
            ]},
        )
        assert resp.status_code == 201
        assert len(resp.json()) == 2


def test_stream_users(client):
    async def mock_stream():
        from models import UserResponse
        from datetime import datetime
        yield UserResponse(id=1, name="Test", email="t@test.com", created_at=datetime.now())

    with patch("user_service.user_service.stream_users", mock_stream):
        resp = client.get("/users/stream")
        assert resp.status_code == 200
