package main

import (
	"log/slog"
	"net/http"

	"github.com/gin-gonic/gin"
)

func main() {
	setupMetrics()

	orderService := NewOrderService()
	orderHandler := NewOrderHandler(orderService)

	router := gin.Default()
	router.Use(prometheusMiddleware())
	router.Use(gin.Recovery())

	router.POST("/orders", orderHandler.CreateOrder)
	router.GET("/orders/:orderId", orderHandler.GetOrder)
	router.GET("/orders/count", orderHandler.GetOrderCount)

	router.GET("/actuator/health", healthHandler)
	router.GET("/actuator/readiness", readinessHandler)
	router.GET("/actuator/liveness", livenessHandler)

	router.GET("/metrics", gin.WrapH(getPrometheusHandler()))

	slog.Info("Starting go-observability service", "port", 8091)
	if err := router.Run(":8091"); err != nil {
		slog.Error("Failed to start server", "error", err)
		http.ListenAndServe(":8091", nil)
	}
}
