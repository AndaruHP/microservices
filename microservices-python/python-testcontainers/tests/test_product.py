import pytest
import tempfile
import os
from fastapi.testclient import TestClient
from main import app
import repository


@pytest.fixture(autouse=True)
def reset_db():
    fd, path = tempfile.mkstemp(suffix=".db")
    os.close(fd)
    repository.init_db(path)
    yield
    os.unlink(path)


@pytest.fixture
def client():
    return TestClient(app)


def test_create_product(client):
    resp = client.post("/products/", json={
        "name": "Widget",
        "price": 29.99,
        "stock": 100
    })
    assert resp.status_code == 201
    product = resp.json()
    assert product["name"] == "Widget"
    assert product["price"] == 29.99
    assert product["stock"] == 100


def test_get_product(client):
    create_resp = client.post("/products/", json={
        "name": "Gadget",
        "price": 49.99,
        "stock": 50
    })
    product_id = create_resp.json()["id"]

    resp = client.get(f"/products/{product_id}")
    assert resp.status_code == 200
    assert resp.json()["id"] == product_id


def test_update_product(client):
    create_resp = client.post("/products/", json={
        "name": "Thing",
        "price": 9.99,
        "stock": 200
    })
    product_id = create_resp.json()["id"]

    resp = client.put(f"/products/{product_id}", json={
        "price": 14.99,
        "stock": 180
    })
    assert resp.status_code == 200
    updated = resp.json()
    assert updated["price"] == 14.99
    assert updated["stock"] == 180
    assert updated["name"] == "Thing"


def test_delete_product(client):
    create_resp = client.post("/products/", json={
        "name": "DeleteMe",
        "price": 1.99,
        "stock": 10
    })
    product_id = create_resp.json()["id"]

    resp = client.delete(f"/products/{product_id}")
    assert resp.status_code == 204

    resp = client.get(f"/products/{product_id}")
    assert resp.status_code == 404


def test_product_not_found(client):
    resp = client.get("/products/nonexistent-id")
    assert resp.status_code == 404


def test_create_product_validation(client):
    resp = client.post("/products/", json={
        "name": "",
        "price": -5,
        "stock": -1
    })
    assert resp.status_code == 422
