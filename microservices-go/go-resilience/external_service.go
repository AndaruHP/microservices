package main

import (
	"fmt"
	"math/rand"
	"sync/atomic"
	"time"

	"github.com/gin-gonic/gin"
)

type ExternalServiceHandler struct {
	service *ExternalService
}

func NewExternalServiceHandler() *ExternalServiceHandler {
	return &ExternalServiceHandler{
		service: NewExternalService(),
	}
}

func (h *ExternalServiceHandler) Call(c *gin.Context) {
	result, err := h.service.Call()
	if err != nil {
		c.JSON(500, gin.H{
			"error":   err.Error(),
			"message": "external service call failed",
		})
		return
	}

	c.JSON(200, gin.H{
		"message": result,
	})
}

func (h *ExternalServiceHandler) SetFail(c *gin.Context) {
	h.service.SetShouldFail(true)
	c.JSON(200, gin.H{"message": "external service set to FAIL mode"})
}

func (h *ExternalServiceHandler) SetRecover(c *gin.Context) {
	h.service.SetShouldFail(false)
	c.JSON(200, gin.H{"message": "external service set to RECOVER mode"})
}

func (h *ExternalServiceHandler) GetCount(c *gin.Context) {
	c.JSON(200, gin.H{
		"call_count": h.service.GetCallCount(),
	})
}

func simulateSlowOperation(duration time.Duration) (string, error) {
	time.Sleep(duration)
	if rand.Float64() < 0.3 {
		return "", fmt.Errorf("random failure during slow operation")
	}
	return fmt.Sprintf("completed after %v", duration), nil
}

func atomicBool(b bool) *atomic.Bool {
	var ab atomic.Bool
	ab.Store(b)
	return &ab
}
