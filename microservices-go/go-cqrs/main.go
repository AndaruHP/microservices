package main

import (
	"log/slog"

	"github.com/gin-gonic/gin"
)

func main() {
	eventStore := NewEventStore()
	cmdHandler := NewCommandHandler(eventStore)
	queryHandler := NewQueryHandler(eventStore)

	gin.SetMode(gin.ReleaseMode)
	r := gin.Default()

	api := r.Group("/products")
	{
		api.POST("", cmdHandler.Create)
		api.PUT("/:id", cmdHandler.Update)
		api.DELETE("/:id", cmdHandler.Delete)
		api.GET("/:id", queryHandler.GetByID)
		api.GET("", queryHandler.GetAll)
		api.GET("/:id/history", queryHandler.GetHistory)
	}

	slog.Info("Starting go-cqrs service", "port", 8087)
	if err := r.Run(":8087"); err != nil {
		slog.Error("Failed to start server", "error", err)
	}
}
