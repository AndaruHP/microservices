import pytest
from unittest.mock import MagicMock, patch
from fastapi.testclient import TestClient
from main import app


@pytest.fixture
def client():
    with patch("main.check_connection"):
        with TestClient(app) as c:
            yield c


def test_set_and_get_data(client):
    with patch("redis_config.get_redis") as mock_redis:
        mock_redis.return_value.get.return_value = None
        mock_redis.return_value.set.return_value = True

        resp = client.post("/data/testkey", json={"value": "test"})
        assert resp.status_code == 201

        mock_redis.return_value.get.return_value = "test"
        resp = client.get("/data/testkey")
        assert resp.status_code == 200
        assert resp.json()["value"] == "test"


def test_delete_data(client):
    with patch("redis_config.get_redis") as mock_redis:
        mock_redis.return_value.delete.return_value = 1
        with patch("cache_service.cache_service.delete", return_value=True):
            resp = client.delete("/data/testkey")
            assert resp.status_code == 200


def test_delete_data_not_found(client):
    with patch("redis_config.get_redis") as mock_redis:
        mock_redis.return_value.delete.return_value = 0
        resp = client.delete("/data/nonexistent")
        assert resp.status_code == 404


def test_notify(client):
    with patch("pubsub.pubsub_service.publish", return_value=True):
        resp = client.post("/data/notify", json={"channel": "test", "message": {"text": "hi"}})
        assert resp.status_code == 200


def test_notify_failure(client):
    with patch("pubsub.pubsub_service.publish", return_value=False):
        resp = client.post("/data/notify", json={"channel": "test", "message": {}})
        assert resp.status_code == 500


def test_acquire_lock(client):
    with patch("lock_service.lock_service.acquire_lock", return_value="lock-123"):
        resp = client.post("/locks/acquire/res-1", json={"ttl": 30})
        assert resp.status_code == 200
        assert resp.json()["lock_id"] == "lock-123"


def test_acquire_lock_conflict(client):
    with patch("lock_service.lock_service.acquire_lock", return_value=None):
        resp = client.post("/locks/acquire/res-1", json={"ttl": 30})
        assert resp.status_code == 409


def test_execute_lock(client):
    with patch("lock_service.lock_service.release_lock", return_value=True):
        resp = client.post("/locks/execute/res-1", json={"lock_id": "lock-123"})
        assert resp.status_code == 200


def test_execute_lock_missing_id(client):
    resp = client.post("/locks/execute/res-1", json={})
    assert resp.status_code == 400
