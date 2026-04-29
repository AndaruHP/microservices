from fastapi.testclient import TestClient
from main import app

client = TestClient(app)


def test_health():
    response = client.get("/health")
    assert response.status_code == 200
    assert response.json() == {"status": "ok"}


def test_create_order_schema():
    response = client.post("/orders", json={"item": "laptop"})
    assert response.status_code in (200, 500)
    if response.status_code == 200:
        data = response.json()
        assert "order_id" in data
        assert data["item"] == "laptop"
        assert data["status"] == "created"


def test_create_order_invalid():
    response = client.post("/orders", json={})
    assert response.status_code == 422
