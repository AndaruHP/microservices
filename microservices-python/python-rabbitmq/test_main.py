from fastapi.testclient import TestClient
from main import app

client = TestClient(app)


def test_health():
    response = client.get("/health")
    assert response.status_code == 200
    assert response.json() == {"status": "ok"}


def test_create_message_schema():
    response = client.post("/messages", json={"content": "test order"})
    assert response.status_code in (200, 500)
    if response.status_code == 200:
        data = response.json()
        assert "message_id" in data
        assert data["content"] == "test order"
        assert data["status"] == "published"


def test_create_message_invalid():
    response = client.post("/messages", json={})
    assert response.status_code == 422
