import pytest
from fastapi.testclient import TestClient
from main import app

client = TestClient(app)


def test_health():
    resp = client.get("/health")
    assert resp.status_code == 200
    data = resp.json()
    assert data["status"] == "healthy"
    assert "uptime_seconds" in data


def test_create_and_get_order():
    resp = client.post("/orders/", json={
        "product": "Gadget",
        "quantity": 3,
        "customer": "Bob"
    })
    assert resp.status_code == 201
    order = resp.json()
    assert order["product"] == "Gadget"
    assert order["quantity"] == 3
    assert order["customer"] == "Bob"
    assert order["status"] == "created"

    resp = client.get(f"/orders/{order['id']}")
    assert resp.status_code == 200
    assert resp.json()["id"] == order["id"]


def test_order_count():
    client.post("/orders/", json={
        "product": "Thing",
        "quantity": 1,
        "customer": "Eve"
    })
    resp = client.get("/orders/count")
    assert resp.status_code == 200
    assert resp.json()["count"] >= 1


def test_get_order_not_found():
    resp = client.get("/orders/nonexistent-id")
    assert resp.status_code == 404


def test_metrics_endpoint():
    resp = client.get("/metrics")
    assert resp.status_code == 200
    assert "orders_created_total" in resp.text or "# HELP" in resp.text
