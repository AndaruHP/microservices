package main

import (
	"github.com/gin-gonic/gin"
	"time"
)

type BulkheadHandler struct {
	service *BulkheadService
}

func NewBulkheadHandler(maxConcurrency int) *BulkheadHandler {
	return &BulkheadHandler{
		service: NewBulkheadService(maxConcurrency),
	}
}

func (h *BulkheadHandler) Execute(c *gin.Context) {
	var body struct {
		Duration int `json:"duration" binding:"required"`
	}
	if err := c.ShouldBindJSON(&body); err != nil {
		c.JSON(400, gin.H{"error": err.Error()})
		return
	}

	err := h.service.Execute(func() {
		time.Sleep(time.Duration(body.Duration) * time.Millisecond)
	})

	if err != nil {
		c.JSON(429, gin.H{
			"error":    err.Error(),
			"message":  "bulkhead full, try again later",
			"slots":    h.service.AvailableSlots(),
		})
		return
	}

	c.JSON(200, gin.H{
		"message":     "operation completed",
		"slots_used":  cap(h.service.semaphore) - h.service.AvailableSlots(),
		"slots_total": cap(h.service.semaphore),
	})
}
