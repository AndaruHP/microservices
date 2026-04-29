package main

import (
	"time"
)

type RedisData struct {
	Key   string      `json:"key"`
	Value interface{} `json:"value"`
	TTL   time.Duration `json:"ttl,omitempty"`
}

type RateLimitResult struct {
	ClientID   string `json:"client_id"`
	Allowed    bool   `json:"allowed"`
	Remaining  int64  `json:"remaining"`
	ResetAt    string `json:"reset_at"`
	Limit      int64  `json:"limit"`
	WindowSize int64  `json:"window_seconds"`
}

type LockRequest struct {
	Key        string `json:"key" binding:"required"`
	ClientID   string `json:"client_id"`
	Expiration int64  `json:"expiration"`
}

type LockResponse struct {
	Acquired bool   `json:"acquired"`
	Key      string `json:"key"`
	ClientID string `json:"client_id"`
	Expires  string `json:"expires"`
}

type Notification struct {
	Channel string `json:"channel"`
	Message string `json:"message"`
}

type CacheStats struct {
	Hits   int64 `json:"hits"`
	Misses int64 `json:"misses"`
}
