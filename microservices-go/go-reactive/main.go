package main

import (
	"context"
	"log/slog"

	"github.com/gin-gonic/gin"
)

func main() {
	ctx := context.Background()
	InitDB(ctx)
	defer CloseDB()

	repo := NewUserRepository()
	service := NewUserService(repo)
	handler := NewUserHandler(service)

	gin.SetMode(gin.ReleaseMode)
	r := gin.Default()

	users := r.Group("/users")
	{
		users.POST("", handler.Create)
		users.GET("/:id", handler.GetByID)
		users.PUT("/:id", handler.Update)
		users.DELETE("/:id", handler.Delete)
		users.GET("/search", handler.Search)
		users.GET("/stream", handler.Stream)
		users.GET("/count", handler.Count)
		users.POST("/bulk", handler.BulkCreate)
	}

	slog.Info("Starting go-reactive service", "port", 8090)
	if err := r.Run(":8090"); err != nil {
		slog.Error("Failed to start server", "error", err)
	}
}
