package main

import (
	"context"
	"fmt"
	"log/slog"
	"net/http"
	"time"

	"github.com/gin-gonic/gin"
	"github.com/google/uuid"
)

type OrderService struct {
	repo    *Repository
	saga    *SagaService
	outbox  *OutboxService
}

func NewOrderService(repo *Repository, saga *SagaService, outbox *OutboxService) *OrderService {
	return &OrderService{repo: repo, saga: saga, outbox: outbox}
}

func (s *OrderService) CreateOrder(c *gin.Context) {
	var req struct {
		Customer string  `json:"customer" binding:"required"`
		Amount   float64 `json:"amount" binding:"required,gt=0"`
	}

	if err := c.ShouldBindJSON(&req); err != nil {
		c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
		return
	}

	orderID := uuid.New().String()
	order := &Order{
		ID:        orderID,
		Customer:  req.Customer,
		Amount:    req.Amount,
		Status:    "pending",
		CreatedAt: s.now(),
	}

	if err := s.repo.CreateOrder(order); err != nil {
		slog.Error("failed to create order", "error", err)
		c.JSON(http.StatusInternalServerError, gin.H{"error": "failed to create order"})
		return
	}

	payload := map[string]string{
		"order_id": orderID,
		"customer": req.Customer,
		"amount":   fmt.Sprintf("%.2f", req.Amount),
	}
	s.outbox.Publish(orderID, "order_created", payload)

	go func() {
		ctx := context.Background()
		if err := s.saga.Execute(ctx, orderID); err != nil {
			slog.Error("saga execution failed", "orderID", orderID, "error", err)
		}
	}()

	slog.Info("order created", "id", orderID, "customer", req.Customer)
	c.JSON(http.StatusAccepted, gin.H{
		"id":      orderID,
		"status":  "pending",
		"message": "order accepted, saga in progress",
	})
}

func (s *OrderService) GetOrder(c *gin.Context) {
	orderID := c.Param("orderId")

	order, err := s.repo.GetOrder(orderID)
	if err != nil {
		slog.Warn("order not found", "id", orderID)
		c.JSON(http.StatusNotFound, gin.H{"error": "order not found"})
		return
	}

	c.JSON(http.StatusOK, order)
}

func (s *OrderService) now() time.Time {
	return time.Now()
}
