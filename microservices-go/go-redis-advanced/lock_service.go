package main

import (
	"context"
	"crypto/rand"
	"encoding/hex"
	"fmt"
	"log/slog"
	"time"

	"github.com/redis/go-redis/v9"
)

type LockService struct {
	client *redis.Client
}

func NewLockService() *LockService {
	return &LockService{client: rdb}
}

func (ls *LockService) AcquireLock(ctx context.Context, key, clientID string, expiration time.Duration) (*LockResponse, error) {
	lockKey := "lock:" + key
	token := generateToken()

	ok, err := ls.client.SetNX(ctx, lockKey, token, expiration).Result()
	if err != nil {
		return nil, fmt.Errorf("failed to acquire lock: %w", err)
	}

	if !ok {
		slog.Warn("Lock already held", "key", key)
		return &LockResponse{
			Acquired: false,
			Key:      key,
		}, nil
	}

	slog.Info("Lock acquired", "key", key, "client", clientID)
	return &LockResponse{
		Acquired: true,
		Key:      key,
		ClientID: clientID,
		Expires:  time.Now().Add(expiration).Format(time.RFC3339),
	}, nil
}

func (ls *LockService) ReleaseLock(ctx context.Context, key, clientID string) error {
	lockKey := "lock:" + key

	script := redis.NewScript(`
		if redis.call("get", KEYS[1]) == ARGV[1] then
			return redis.call("del", KEYS[1])
		else
			return 0
		end
	`)

	result, err := script.Run(ctx, ls.client, []string{lockKey}, clientID).Result()
	if err != nil {
		return fmt.Errorf("failed to release lock: %w", err)
	}

	if result.(int64) == 0 {
		slog.Warn("Lock not held by client", "key", key, "client", clientID)
		return fmt.Errorf("lock not held by client")
	}

	slog.Info("Lock released", "key", key)
	return nil
}

func (ls *LockService) ExecuteWithLock(ctx context.Context, key string, fn func() error) error {
	lockKey := "exec_lock:" + key
	token := generateToken()

	ok, err := ls.client.SetNX(ctx, lockKey, token, 10*time.Second).Result()
	if err != nil {
		return fmt.Errorf("failed to acquire execution lock: %w", err)
	}
	if !ok {
		return fmt.Errorf("could not acquire lock for execution")
	}

	defer func() {
		ls.client.Del(ctx, lockKey)
	}()

	return fn()
}

func generateToken() string {
	b := make([]byte, 16)
	rand.Read(b)
	return hex.EncodeToString(b)
}
