package main

import (
	"fmt"
	"log/slog"
	"net/http"
	"sync"

	"go-multi-service/shared"

	"github.com/gin-gonic/gin"
)

type InventoryService struct {
	mu       sync.RWMutex
	products map[string]*shared.Product
	nextID   int
}

func NewInventoryService() *InventoryService {
	return &InventoryService{
		products: make(map[string]*shared.Product),
		nextID:   1,
	}
}

func (s *InventoryService) AddProduct(product *shared.Product) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	product.ID = fmt.Sprintf("prod-%d", s.nextID)
	s.products[product.ID] = product
	s.nextID++

	slog.Info("Product added", "product_id", product.ID, "name", product.Name)
	return nil
}

func (s *InventoryService) GetProduct(id string) (*shared.Product, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	product, exists := s.products[id]
	if !exists {
		return nil, fmt.Errorf("product %s not found", id)
	}
	return product, nil
}

func (s *InventoryService) UpdateQuantity(id string, quantity int) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	product, exists := s.products[id]
	if !exists {
		return fmt.Errorf("product %s not found", id)
	}
	product.Quantity = quantity
	return nil
}

func main() {
	service := NewInventoryService()

	router := gin.Default()

	router.POST("/products", func(c *gin.Context) {
		var product shared.Product
		if err := c.ShouldBindJSON(&product); err != nil {
			c.JSON(http.StatusBadRequest, shared.NewAPIResponse(nil, err.Error()))
			return
		}

		if err := service.AddProduct(&product); err != nil {
			c.JSON(http.StatusInternalServerError, shared.NewAPIResponse(nil, err.Error()))
			return
		}

		c.JSON(http.StatusCreated, shared.NewAPIResponse(product, ""))
	})

	router.GET("/products/:id", func(c *gin.Context) {
		id := c.Param("id")
		product, err := service.GetProduct(id)
		if err != nil {
			c.JSON(http.StatusNotFound, shared.NewAPIResponse(nil, err.Error()))
			return
		}
		c.JSON(http.StatusOK, shared.NewAPIResponse(product, ""))
	})

	router.PUT("/products/:id/quantity", func(c *gin.Context) {
		id := c.Param("id")
		var body struct {
			Quantity int `json:"quantity"`
		}
		if err := c.ShouldBindJSON(&body); err != nil {
			c.JSON(http.StatusBadRequest, shared.NewAPIResponse(nil, err.Error()))
			return
		}

		if err := service.UpdateQuantity(id, body.Quantity); err != nil {
			c.JSON(http.StatusNotFound, shared.NewAPIResponse(nil, err.Error()))
			return
		}

		c.JSON(http.StatusOK, shared.NewAPIResponse(gin.H{"id": id, "quantity": body.Quantity}, ""))
	})

	router.GET("/health", func(c *gin.Context) {
		c.JSON(http.StatusOK, gin.H{"status": "UP", "service": "inventory-service"})
	})

	slog.Info("Starting inventory-service", "port", 8095)
	if err := router.Run(":8095"); err != nil {
		slog.Error("Failed to start inventory-service", "error", err)
	}
}
