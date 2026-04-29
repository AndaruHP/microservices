package main

import (
	"context"
	"log/slog"

	"github.com/gin-gonic/gin"
)

func main() {
	ctx := context.Background()

	tp, err := setupTracing(ctx)
	if err != nil {
		slog.Error("Failed to setup tracing", "error", err)
		return
	}
	defer shutdownTracing(ctx, tp)

	orderService := NewOrderService()
	orderHandler := NewOrderHandler(orderService)

	router := gin.Default()
	router.Use(setupTracingMiddleware())

	router.POST("/orders", orderHandler.CreateOrder)
	router.GET("/orders/:orderId", orderHandler.GetOrder)

	slog.Info("Starting go-tracing service", "port", 8092)
	if err := router.Run(":8092"); err != nil {
		slog.Error("Failed to start server", "error", err)
	}
}
