package main

import (
	"fmt"
	"sync"
	"time"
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

func (s *OrderService) CreateOrder(order *Order) error {
	start := time.Now()

	s.mu.Lock()
	order.ID = fmt.Sprintf("ord-%d", time.Now().UnixNano())
	order.CreatedAt = time.Now()
	order.Status = "CREATED"
	s.orders[order.ID] = order
	s.mu.Unlock()

	incrementOrdersCreated()
	setOrdersGauge(float64(s.CountOrders()))
	observeOrderDuration(time.Since(start))

	return nil
}

func (s *OrderService) GetOrder(id string) (*Order, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()

	order, exists := s.orders[id]
	if !exists {
		return nil, fmt.Errorf("order %s not found", id)
	}

	return order, nil
}

func (s *OrderService) CountOrders() int {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return len(s.orders)
}
