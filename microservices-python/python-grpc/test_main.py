from fastapi.testclient import TestClient
from main import app

client = TestClient(app)


def test_health():
    response = client.get("/health")
    assert response.status_code == 200
    assert response.json() == {"status": "ok"}


def test_create_order():
    response = client.post("/api/orders", json={"customer": "alice", "item": "laptop", "quantity": 1})
    assert response.status_code == 200
    data = response.json()
    assert data["customer"] == "alice"
    assert data["item"] == "laptop"
    assert data["quantity"] == 1
    assert data["status"] == "created"


def test_get_orders():
    client.post("/api/orders", json={"customer": "bob", "item": "keyboard", "quantity": 2})
    response = client.get("/api/orders/bob")
    assert response.status_code == 200
    data = response.json()
    assert data["customer"] == "bob"
    assert len(data["orders"]) >= 1


def test_create_order_invalid():
    response = client.post("/api/orders", json={"item": "laptop"})
    assert response.status_code == 422
