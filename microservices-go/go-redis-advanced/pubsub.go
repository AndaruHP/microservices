package main

import (
	"context"
	"log/slog"

	"github.com/gin-gonic/gin"
	"github.com/redis/go-redis/v9"
)

type PubSubService struct {
	client *redis.Client
}

func NewPubSubService() *PubSubService {
	return &PubSubService{client: rdb}
}

func (ps *PubSubService) Publish(c *gin.Context) {
	var req Notification
	if err := c.ShouldBindJSON(&req); err != nil {
		c.JSON(400, gin.H{"error": err.Error()})
		return
	}

	if err := ps.client.Publish(c.Request.Context(), req.Channel, req.Message).Err(); err != nil {
		c.JSON(500, gin.H{"error": err.Error()})
		return
	}

	slog.Info("Published message", "channel", req.Channel, "message", req.Message)
	c.JSON(200, gin.H{"message": "published", "channel": req.Channel})
}

func (ps *PubSubService) Subscribe(ctx context.Context, channel string, handler func(message string)) {
	pubsub := ps.client.Subscribe(ctx, channel)
	defer pubsub.Close()

	ch := pubsub.Channel()
	for msg := range ch {
		slog.Info("Received message", "channel", msg.Channel, "message", msg.Payload)
		handler(msg.Payload)
	}
}

func (ps *PubSubService) TestSubscribe(c *gin.Context) {
	channel := c.Param("channel")
	if channel == "" {
		channel = "default"
	}

	ctx := c.Request.Context()
	pubsub := ps.client.Subscribe(ctx, channel)
	defer pubsub.Close()

	ch := pubsub.Channel()
	select {
	case msg := <-ch:
		c.JSON(200, gin.H{
			"channel": msg.Channel,
			"message": msg.Payload,
		})
	case <-ctx.Done():
		c.JSON(408, gin.H{"error": "subscription timeout"})
	}
}
