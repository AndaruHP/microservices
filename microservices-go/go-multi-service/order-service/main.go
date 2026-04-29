package main

import (
	"fmt"
	"log/slog"
	"net/http"
	"sync"

	"go-multi-service/shared"

	"github.com/gin-gonic/gin"
)

type OrderService struct {
	mu     sync.RWMutex
	orders map[string]*shared.Order
	nextID int
}

func NewOrderService() *OrderService {
	return &OrderService{
		orders: make(map[string]*shared.Order),
		nextID: 1,
	}
}

func (s *OrderService) CreateOrder(order *shared.Order) error {
	s.mu.Lock()
	defer s.mu.Unlock()

	order.ID = fmt.Sprintf("order-%d", s.nextID)
	order.Status = "CREATED"
	s.orders[order.ID] = order
	s.nextID++

	slog.Info("Order created", "order_id", order.ID, "customer", order.Customer)
	return nil
}

func (s *OrderService) GetOrder(id string) (*shared.Order, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	order, exists := s.orders[id]
	if !exists {
		return nil, fmt.Errorf("order %s not found", id)
	}
	return order, nil
}

func main() {
	service := NewOrderService()

	router := gin.Default()

	router.POST("/orders", func(c *gin.Context) {
		var order shared.Order
		if err := c.ShouldBindJSON(&order); err != nil {
			c.JSON(http.StatusBadRequest, shared.NewAPIResponse(nil, err.Error()))
			return
		}

		if err := service.CreateOrder(&order); err != nil {
			c.JSON(http.StatusInternalServerError, shared.NewAPIResponse(nil, err.Error()))
			return
		}

		c.JSON(http.StatusCreated, shared.NewAPIResponse(order, ""))
	})

	router.GET("/orders/:id", func(c *gin.Context) {
		id := c.Param("id")
		order, err := service.GetOrder(id)
		if err != nil {
			c.JSON(http.StatusNotFound, shared.NewAPIResponse(nil, err.Error()))
			return
		}
		c.JSON(http.StatusOK, shared.NewAPIResponse(order, ""))
	})

	router.GET("/health", func(c *gin.Context) {
		c.JSON(http.StatusOK, gin.H{"status": "UP", "service": "order-service"})
	})

	slog.Info("Starting order-service", "port", 8094)
	if err := router.Run(":8094"); err != nil {
		slog.Error("Failed to start order-service", "error", err)
	}
}
