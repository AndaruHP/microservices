import pytest
from fastapi.testclient import TestClient
from main import app

client = TestClient(app)


@pytest.fixture(autouse=True)
def reset_events():
    from event_store import event_store
    event_store._events.clear()
    yield


def test_create_product():
    response = client.post("/products", json={"name": "Widget", "price": 19.99, "quantity": 100})
    assert response.status_code == 201
    product_id = response.json()
    assert product_id


def test_get_product_not_found():
    response = client.get("/products/nonexistent")
    assert response.status_code == 404


def test_full_crud_flow():
    create_resp = client.post("/products", json={"name": "Gadget", "price": 49.99, "quantity": 10})
    assert create_resp.status_code == 201
    product_id = create_resp.json()

    get_resp = client.get(f"/products/{product_id}")
    assert get_resp.status_code == 200
    data = get_resp.json()
    assert data["name"] == "Gadget"
    assert data["price"] == 49.99

    update_resp = client.put(f"/products/{product_id}", json={"price": 39.99})
    assert update_resp.status_code == 200

    get_after = client.get(f"/products/{product_id}")
    assert get_after.json()["price"] == 39.99

    delete_resp = client.delete(f"/products/{product_id}")
    assert delete_resp.status_code == 200

    get_deleted = client.get(f"/products/{product_id}")
    assert get_deleted.status_code == 404


def test_list_products():
    client.post("/products", json={"name": "A", "price": 1.0, "quantity": 1})
    client.post("/products", json={"name": "B", "price": 2.0, "quantity": 2})
    resp = client.get("/products")
    assert resp.status_code == 200
    assert len(resp.json()) == 2


def test_update_no_fields():
    create_resp = client.post("/products", json={"name": "X", "price": 5.0, "quantity": 1})
    product_id = create_resp.json()
    resp = client.put(f"/products/{product_id}", json={})
    assert resp.status_code == 400
