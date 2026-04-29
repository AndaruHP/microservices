package main

import (
	"log/slog"
	"time"

	"github.com/gin-gonic/gin"
	"github.com/sony/gobreaker"
)

func main() {
	cbService := NewCircuitBreakerService()
	bulkheadHandler := NewBulkheadHandler(5)
	rateLimiterHandler := NewRateLimiterHandler(10, 1)
	timeLimiterHandler := NewTimeLimiterHandler(5)
	externalHandler := NewExternalServiceHandler()
	retryService := NewRetryService(3, 100*time.Millisecond)

	gin.SetMode(gin.ReleaseMode)
	r := gin.Default()

	resilience := r.Group("/resilience")
	{
		resilience.POST("/circuit-breaker", func(c *gin.Context) {
			result, err := cbService.Execute(func() (interface{}, error) {
				return externalHandler.service.Call()
			})

			c.JSON(200, gin.H{
				"result":            result,
				"error":             err,
				"circuit_state":     cbService.State(),
			})
		})

		resilience.POST("/bulkhead", bulkheadHandler.Execute)

		resilience.POST("/rate-limiter", rateLimiterHandler.Check)

		resilience.POST("/time-limiter", timeLimiterHandler.Execute)

		resilience.POST("/external-service/fail", externalHandler.SetFail)
		resilience.POST("/external-service/recover", externalHandler.SetRecover)
		resilience.GET("/external-service/count", externalHandler.GetCount)

		resilience.POST("/retry", func(c *gin.Context) {
			callCount := 0
			err := retryService.Execute(func() error {
				callCount++
				_, err := externalHandler.service.Call()
				return err
			})

			c.JSON(200, gin.H{
				"attempts": callCount,
				"error":    err,
				"message": func() string {
					if err == nil {
						return "succeeded after retries"
					}
					return "failed after all retries"
				}(),
			})
		})
	}

	slog.Info("Starting go-resilience service", "port", 8089)
	if err := r.Run(":8089"); err != nil {
		slog.Error("Failed to start server", "error", err)
	}
}

func init() {
	_ = gobreaker.Settings{}
}
