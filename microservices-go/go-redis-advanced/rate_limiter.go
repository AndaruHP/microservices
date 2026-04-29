package main

import (
	"context"
	"fmt"
	"time"

	"github.com/redis/go-redis/v9"
)

type RateLimiter struct {
	client *redis.Client
}

func NewRateLimiter() *RateLimiter {
	return &RateLimiter{client: rdb}
}

func (rl *RateLimiter) IsAllowed(ctx context.Context, clientID string, limit int64, window time.Duration) (*RateLimitResult, error) {
	key := fmt.Sprintf("ratelimit:%s", clientID)
	now := time.Now()

	pipe := rl.client.Pipeline()
	windowStart := now.Add(-window).UnixNano()

	pipe.ZRemRangeByScore(ctx, key, "0", fmt.Sprintf("%d", windowStart))
	pipe.ZAdd(ctx, key, redis.Z{
		Score:  float64(now.UnixNano()),
		Member: fmt.Sprintf("%s:%d", clientID, now.UnixNano()),
	})
	pipe.ZCard(ctx, key)
	pipe.Expire(ctx, key, window)

	cmds, err := pipe.Exec(ctx)
	if err != nil {
		return nil, fmt.Errorf("rate limit check failed: %w", err)
	}

	count := cmds[2].(*redis.IntCmd).Val()
	remaining := limit - count
	if remaining < 0 {
		remaining = 0
	}

	allowed := count <= limit

	return &RateLimitResult{
		ClientID:   clientID,
		Allowed:    allowed,
		Remaining:  remaining,
		ResetAt:    now.Add(window).Format(time.RFC3339),
		Limit:      limit,
		WindowSize: int64(window.Seconds()),
	}, nil
}

func (rl *RateLimiter) Reset(ctx context.Context, clientID string) error {
	key := fmt.Sprintf("ratelimit:%s", clientID)
	return rl.client.Del(ctx, key).Err()
}
