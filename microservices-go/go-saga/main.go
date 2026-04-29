package main

import (
	"fmt"
	"log/slog"
	"os"

	"github.com/gin-gonic/gin"
)

func main() {
	logger := slog.New(slog.NewTextHandler(os.Stdout, &slog.HandlerOptions{
		Level: slog.LevelInfo,
	}))
	slog.SetDefault(logger)

	dsn := os.Getenv("DATABASE_URL")
	if dsn == "" {
		dsn = "postgres://postgres:postgres@localhost:5432/saga?sslmode=disable"
	}

	repo, err := NewRepository(dsn)
	if err != nil {
		slog.Error("failed to connect to database", "error", err)
		os.Exit(1)
	}
	defer repo.Close()

	outbox := NewOutboxService(repo)
	saga := NewSagaService(repo, outbox)
	orderService := NewOrderService(repo, saga, outbox)

	eventListener := NewEventListener(repo)
	go eventListener.Start()

	router := gin.New()
	router.Use(gin.Recovery())
	router.Use(requestLogger())

	router.POST("/orders", orderService.CreateOrder)
	router.GET("/orders/:orderId", orderService.GetOrder)

	router.GET("/health", func(c *gin.Context) {
		c.JSON(200, gin.H{"status": "ok"})
	})

	slog.Info("Saga service starting", "port", 8086)
	addr := fmt.Sprintf(":%d", 8086)
	if err := router.Run(addr); err != nil {
		slog.Error("server failed", "error", err)
		os.Exit(1)
	}
}

func requestLogger() gin.HandlerFunc {
	return func(c *gin.Context) {
		c.Next()
		slog.Info("request",
			"method", c.Request.Method,
			"path", c.Request.URL.Path,
			"status", c.Writer.Status(),
		)
	}
}
