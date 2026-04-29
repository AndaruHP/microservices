package main

import (
	"testing"
)

func TestDefaultConfig(t *testing.T) {
	cfg := DefaultConfig()
	if len(cfg.Routes) != 3 {
		t.Errorf("expected 3 routes, got %d", len(cfg.Routes))
	}
	if cfg.RateLimit != 100 {
		t.Errorf("expected rate limit 100, got %d", cfg.RateLimit)
	}
}

func TestRoutePrefix(t *testing.T) {
	cfg := DefaultConfig()
	tests := []struct {
		path     string
		expected string
	}{
		{"/api/orders/1", "/api/orders"},
		{"/api/users/1", "/api/users"},
		{"/api/products", "/api/products"},
		{"/health", ""},
	}

	for _, tt := range tests {
		result := routePrefix(tt.path, cfg.Routes)
		if result != tt.expected {
			t.Errorf("routePrefix(%q) = %q, want %q", tt.path, result, tt.expected)
		}
	}
}

func TestCircuitBreaker(t *testing.T) {
	cb := newCircuitBreaker(3, 10)

	if !cb.Allow() {
		t.Error("expected circuit breaker to allow initially")
	}

	cb.RecordFailure()
	cb.RecordFailure()
	cb.RecordFailure()

	if cb.Allow() {
		t.Error("expected circuit breaker to be open after threshold failures")
	}

	cb.RecordSuccess()
	if cb.state != "closed" {
		t.Error("expected circuit breaker to close on success")
	}
}

func TestRateLimiter(t *testing.T) {
	rl := newRateLimiter(10, 20)
	limiter := rl.getLimiter("127.0.0.1")
	if limiter == nil {
		t.Error("expected limiter")
	}

	limiter2 := rl.getLimiter("127.0.0.1")
	if limiter != limiter2 {
		t.Error("expected same limiter for same IP")
	}
}
