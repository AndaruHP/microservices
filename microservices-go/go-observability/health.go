package main

import (
	"github.com/gin-gonic/gin"
	"net/http"
	"runtime"
	"time"
)

type HealthResponse struct {
	Status    string `json:"status"`
	Timestamp string `json:"timestamp"`
	Uptime    string `json:"uptime"`
	Goroutines int   `json:"goroutines"`
}

var startTime time.Time

func init() {
	startTime = time.Now()
}

func healthHandler(c *gin.Context) {
	response := HealthResponse{
		Status:    "UP",
		Timestamp: time.Now().Format(time.RFC3339),
		Uptime:    time.Since(startTime).String(),
		Goroutines: runtime.NumGoroutine(),
	}
	c.JSON(http.StatusOK, response)
}

func readinessHandler(c *gin.Context) {
	c.JSON(http.StatusOK, gin.H{"status": "READY"})
}

func livenessHandler(c *gin.Context) {
	c.JSON(http.StatusOK, gin.H{"status": "ALIVE"})
}
