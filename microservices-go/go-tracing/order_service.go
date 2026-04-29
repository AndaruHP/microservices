package main

import (
	"context"
	"fmt"
	"log/slog"
	"sync"
	"time"

	"go.opentelemetry.io/otel"
	"go.opentelemetry.io/otel/attribute"
	"go.opentelemetry.io/otel/codes"
)

type OrderService struct {
	mu     sync.RWMutex
	orders map[string]*Order
}

func NewOrderService() *OrderService {
	return &OrderService{
		orders: make(map[string]*Order),
	}
}

func (s *OrderService) CreateOrder(ctx context.Context, order *Order) error {
	tracer := otel.Tracer("order-service")
	ctx, span := tracer.Start(ctx, "CreateOrder")
	defer span.End()

	slog.InfoContext(ctx, "Creating order", "customer", order.Customer, "product", order.Product)

	s.mu.Lock()
	order.ID = fmt.Sprintf("ord-%d", time.Now().UnixNano())
	order.CreatedAt = time.Now()
	order.Status = "CREATED"
	s.orders[order.ID] = order
	s.mu.Unlock()

	span.SetAttributes(
		attribute.String("order.id", order.ID),
		attribute.String("order.customer", order.Customer),
		attribute.Int("order.quantity", order.Quantity),
	)

	slog.InfoContext(ctx, "Order created successfully", "order_id", order.ID)
	return nil
}

func (s *OrderService) GetOrder(ctx context.Context, id string) (*Order, error) {
	tracer := otel.Tracer("order-service")
	ctx, span := tracer.Start(ctx, "GetOrder")
	defer span.End()

	s.mu.RLock()
	defer s.mu.RUnlock()

	order, exists := s.orders[id]
	if !exists {
		span.SetStatus(codes.Error, "order not found")
		span.RecordError(fmt.Errorf("order %s not found", id))
		return nil, fmt.Errorf("order %s not found", id)
	}

	span.SetAttributes(
		attribute.String("order.id", order.ID),
		attribute.String("order.status", order.Status),
	)

	return order, nil
}
