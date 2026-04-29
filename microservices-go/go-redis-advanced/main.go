package main

import (
	"context"
	"log/slog"
	"time"

	"github.com/gin-gonic/gin"
)

func main() {
	ctx := context.Background()
	InitRedis(ctx)
	defer CloseRedis()

	lockService := NewLockService()
	rateLimiter := NewRateLimiter()
	cacheService := NewCacheService()
	pubsubService := NewPubSubService()

	gin.SetMode(gin.ReleaseMode)
	r := gin.Default()

	data := r.Group("/data")
	{
		data.GET("/:key", cacheService.GetData)
		data.POST("/:key", cacheService.SetData)
		data.DELETE("/:key", cacheService.DeleteData)
	}

	r.POST("/data/notify", pubsubService.Publish)

	rl := r.Group("/rate-limit")
	{
		rl.GET("/:clientId", func(c *gin.Context) {
			clientID := c.Param("clientId")
			result, err := rateLimiter.IsAllowed(c.Request.Context(), clientID, 10, time.Minute)
			if err != nil {
				c.JSON(500, gin.H{"error": err.Error()})
				return
			}
			c.JSON(200, result)
		})
	}

	locks := r.Group("/locks")
	{
		locks.POST("/acquire/:lockKey", func(c *gin.Context) {
			key := c.Param("lockKey")
			clientID := c.DefaultQuery("client", "default-client")

			resp, err := lockService.AcquireLock(c.Request.Context(), key, clientID, 30*time.Second)
			if err != nil {
				c.JSON(500, gin.H{"error": err.Error()})
				return
			}
			c.JSON(200, resp)
		})

		locks.POST("/execute/:lockKey", func(c *gin.Context) {
			key := c.Param("lockKey")
			err := lockService.ExecuteWithLock(c.Request.Context(), key, func() error {
				slog.Info("Executing locked operation", "key", key)
				time.Sleep(100 * time.Millisecond)
				return nil
			})
			if err != nil {
				c.JSON(409, gin.H{"error": err.Error()})
				return
			}
			c.JSON(200, gin.H{"message": "operation completed", "key": key})
		})
	}

	slog.Info("Starting go-redis-advanced service", "port", 8088)
	if err := r.Run(":8088"); err != nil {
		slog.Error("Failed to start server", "error", err)
	}
}
