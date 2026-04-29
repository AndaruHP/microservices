package main

import (
	"context"
	"log/slog"
	"time"

	"github.com/redis/go-redis/v9"
)

var rdb *redis.Client

func InitRedis(ctx context.Context) {
	rdb = redis.NewClient(&redis.Options{
		Addr:     "localhost:6379",
		Password: "",
		DB:       0,
	})

	if err := rdb.Ping(ctx).Err(); err != nil {
		slog.Error("Failed to connect to Redis", "error", err)
		return
	}
	slog.Info("Connected to Redis")
}

func GetRedisClient() *redis.Client {
	return rdb
}

func CloseRedis() {
	if rdb != nil {
		rdb.Close()
	}
}

type RedisCache struct {
	client *redis.Client
	hits   int64
	misses int64
}

func NewRedisCache() *RedisCache {
	return &RedisCache{client: rdb}
}

func (c *RedisCache) Get(ctx context.Context, key string) (string, bool) {
	val, err := c.client.Get(ctx, key).Result()
	if err == redis.Nil {
		c.misses++
		return "", false
	} else if err != nil {
		c.misses++
		return "", false
	}
	c.hits++
	return val, true
}

func (c *RedisCache) Set(ctx context.Context, key string, value interface{}, ttl time.Duration) error {
	return c.client.Set(ctx, key, value, ttl).Err()
}

func (c *RedisCache) Delete(ctx context.Context, key string) error {
	return c.client.Del(ctx, key).Err()
}

func (c *RedisCache) Stats() CacheStats {
	return CacheStats{Hits: c.hits, Misses: c.misses}
}
