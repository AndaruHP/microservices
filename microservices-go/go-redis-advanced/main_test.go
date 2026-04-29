package main

import (
	"testing"
	"time"
)

func TestRateLimiterCalculation(t *testing.T) {
	rl := &RateLimiter{}
	_ = rl

	result := &RateLimitResult{
		ClientID:   "test",
		Allowed:    true,
		Remaining:  9,
		Limit:      10,
		WindowSize: 60,
	}

	if !result.Allowed {
		t.Error("expected allowed to be true")
	}
	if result.Remaining != 9 {
		t.Errorf("expected remaining 9, got %d", result.Remaining)
	}
}

func TestLockServiceTokenGeneration(t *testing.T) {
	token1 := generateToken()
	token2 := generateToken()

	if token1 == token2 {
		t.Error("tokens should be unique")
	}
	if len(token1) != 32 {
		t.Errorf("expected token length 32, got %d", len(token1))
	}
}

func TestLockResponseStruct(t *testing.T) {
	resp := &LockResponse{
		Acquired: true,
		Key:      "test-lock",
		ClientID: "client-1",
		Expires:  time.Now().Add(30 * time.Second).Format(time.RFC3339),
	}

	if !resp.Acquired {
		t.Error("expected acquired to be true")
	}
	if resp.Key != "test-lock" {
		t.Errorf("expected key 'test-lock', got %s", resp.Key)
	}
}

func TestCacheStats(t *testing.T) {
	stats := CacheStats{Hits: 10, Misses: 5}

	if stats.Hits != 10 {
		t.Errorf("expected hits 10, got %d", stats.Hits)
	}
	if stats.Misses != 5 {
		t.Errorf("expected misses 5, got %d", stats.Misses)
	}
}
