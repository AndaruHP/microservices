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

	eventService := NewEventService(1000)
	sseHandler := NewSSEHandler(eventService)

	router := gin.New()
	router.Use(gin.Recovery())
	router.Use(requestLogger())

	router.GET("/stream/events", sseHandler.StreamEvents)
	router.GET("/stream/events/:type", sseHandler.StreamEventsFiltered)
	router.GET("/events", sseHandler.GetEvents)
	router.GET("/events/count", sseHandler.GetEventCount)

	slog.Info("SSE server starting", "port", 8085)
	if err := router.Run(":8085"); err != nil {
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
