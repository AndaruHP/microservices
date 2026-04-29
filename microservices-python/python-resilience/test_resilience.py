import pytest
import asyncio
from unittest.mock import patch, AsyncMock
from fastapi.testclient import TestClient
from main import app


@pytest.fixture
def client():
    with TestClient(app) as c:
        yield c


def test_circuit_breaker_success(client):
    with patch("main.external_service_call", new_callable=AsyncMock) as mock:
        mock.return_value = {"status": "ok"}
        resp = client.post("/resilience/circuit-breaker")
        assert resp.status_code == 200
        assert resp.json()["pattern"] == "circuit-breaker"


def test_bulkhead(client):
    resp = client.post("/resilience/bulkhead")
    assert resp.status_code == 200
    assert resp.json()["pattern"] == "bulkhead"


def test_rate_limiter(client):
    resp = client.post("/resilience/rate-limiter")
    assert resp.status_code == 200
    assert "stats" in resp.json()


def test_enable_fail(client):
    resp = client.post("/resilience/external-service/fail")
    assert resp.status_code == 200
    assert "enabled" in resp.json()["message"]


def test_recover(client):
    resp = client.post("/resilience/external-service/recover")
    assert resp.status_code == 200
    assert "recovered" in resp.json()["message"]


def test_get_count(client):
    resp = client.get("/resilience/external-service/count")
    assert resp.status_code == 200
    assert "call_count" in resp.json()
    assert "circuit" in resp.json()


def test_time_limiter_timeout(client):
    resp = client.post("/resilience/time-limiter")
    assert resp.status_code == 504
