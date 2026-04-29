package main

import (
	"log/slog"
	"os"

	"github.com/gin-gonic/gin"
)

func main() {
	logger := slog.New(slog.NewTextHandler(os.Stdout, &slog.HandlerOptions{
		Level: slog.LevelInfo,
	}))
	slog.SetDefault(logger)

	cfg := DefaultConfig()
	gateway := NewGateway(cfg)

	router := gin.New()
	router.Use(gin.Recovery())
	router.Use(LoggingMiddleware())
	router.Use(RateLimitMiddleware())
	router.Use(CircuitBreakerMiddleware())

	for _, route := range cfg.Routes {
		router.GET(route.PathPrefix+"/*path", gateway.Proxy)
		router.POST(route.PathPrefix+"/*path", gateway.Proxy)
		router.PUT(route.PathPrefix+"/*path", gateway.Proxy)
		router.DELETE(route.PathPrefix+"/*path", gateway.Proxy)
	}

	router.GET("/health", func(c *gin.Context) {
		c.JSON(200, gin.H{"status": "ok"})
	})

	slog.Info("API Gateway starting", "port", 8080)
	if err := router.Run(":8080"); err != nil {
		slog.Error("server failed", "error", err)
		os.Exit(1)
	}
}
