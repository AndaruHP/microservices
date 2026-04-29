package main

import (
	"time"

	"github.com/gin-gonic/gin"
)

type RateLimiterHandler struct {
	limiter *SimpleRateLimiter
}

func NewRateLimiterHandler(maxTokens int, refillIntervalSeconds int) *RateLimiterHandler {
	return &RateLimiterHandler{
		limiter: NewSimpleRateLimiter(maxTokens, time.Duration(refillIntervalSeconds)*time.Second),
	}
}

func (h *RateLimiterHandler) Check(c *gin.Context) {
	allowed := h.limiter.Allow()

	c.JSON(200, gin.H{
		"allowed": allowed,
		"message": func() string {
			if allowed {
				return "request allowed"
			}
			return "rate limit exceeded, try again later"
		}(),
	})
}
