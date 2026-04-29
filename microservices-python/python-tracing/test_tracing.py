import pytest
from fastapi.testclient import TestClient
from main import app

client = TestClient(app)


def test_create_order():
    resp = client.post("/orders/", json={
        "product": "Widget",
        "quantity": 5,
        "customer": "Alice"
    })
    assert resp.status_code == 201
    order = resp.json()
    assert order["product"] == "Widget"
    assert order["quantity"] == 5
    assert order["customer"] == "Alice"
    assert order["status"] == "created"


def test_get_order():
    create_resp = client.post("/orders/", json={
        "product": "Thing",
        "quantity": 2,
        "customer": "Eve"
    })
    order_id = create_resp.json()["id"]

    resp = client.get(f"/orders/{order_id}")
    assert resp.status_code == 200
    assert resp.json()["id"] == order_id


def test_get_order_not_found():
    resp = client.get("/orders/nonexistent-id")
    assert resp.status_code == 404


def test_create_order_validation():
    resp = client.post("/orders/", json={
        "product": "",
        "quantity": -1,
        "customer": ""
    })
    assert resp.status_code == 422
