package main

import (
	"time"

	"github.com/gin-gonic/gin"
)

type TimeLimiterHandler struct {
	limiter *TimeLimiter
}

func NewTimeLimiterHandler(timeoutSeconds int) *TimeLimiterHandler {
	return &TimeLimiterHandler{
		limiter: NewTimeLimiter(time.Duration(timeoutSeconds) * time.Second),
	}
}

func (h *TimeLimiterHandler) Execute(c *gin.Context) {
	var body struct {
		Duration int `json:"duration" binding:"required"`
	}
	if err := c.ShouldBindJSON(&body); err != nil {
		c.JSON(400, gin.H{"error": err.Error()})
		return
	}

	result, err := h.limiter.Execute(func() (interface{}, error) {
		time.Sleep(time.Duration(body.Duration) * time.Millisecond)
		return gin.H{"message": "completed", "duration_ms": body.Duration}, nil
	})

	if err != nil {
		c.JSON(408, gin.H{
			"error":   err.Error(),
			"message": "operation timed out",
		})
		return
	}

	c.JSON(200, result)
}
