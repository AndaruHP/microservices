from fastapi.testclient import TestClient
from main import app

client = TestClient(app)


def test_health():
    response = client.get("/health")
    assert response.status_code == 200
    assert response.json() == {"status": "ok"}


def test_create_and_list_rooms():
    response = client.post("/rooms", json={"name": "test-room"})
    assert response.status_code == 200
    assert response.json()["name"] == "test-room"

    response = client.get("/rooms")
    assert response.status_code == 200
    assert "test-room" in response.json()["rooms"]


def test_create_duplicate_room():
    client.post("/rooms", json={"name": "dup-room"})
    response = client.post("/rooms", json={"name": "dup-room"})
    assert response.status_code == 409


def test_delete_room():
    client.post("/rooms", json={"name": "to-delete"})
    response = client.delete("/rooms/to-delete")
    assert response.status_code == 200

    response = client.delete("/rooms/nonexistent")
    assert response.status_code == 404


def test_create_room_invalid():
    response = client.post("/rooms", json={})
    assert response.status_code == 422
