package main

import (
	"log/slog"

	"github.com/gin-gonic/gin"
)

func main() {
	db, err := connectDB()
	if err != nil {
		slog.Error("Failed to connect to database", "error", err)
		return
	}
	defer db.Close()

	repo := NewRepository(db)
	if err := repo.Init(nil); err != nil {
		slog.Error("Failed to initialize repository", "error", err)
		return
	}

	service := NewProductService(repo)
	handler := NewProductHandler(service)

	router := gin.Default()

	router.POST("/products", handler.CreateProduct)
	router.GET("/products/:id", handler.GetProduct)
	router.PUT("/products/:id", handler.UpdateProduct)
	router.DELETE("/products/:id", handler.DeleteProduct)

	slog.Info("Starting go-testcontainers service", "port", 8093)
	if err := router.Run(":8093"); err != nil {
		slog.Error("Failed to start server", "error", err)
	}
}
