package main

import "time"

type Order struct {
	ID        string    `json:"id" db:"id"`
	Customer  string    `json:"customer" db:"customer"`
	Amount    float64   `json:"amount" db:"amount"`
	Status    string    `json:"status" db:"status"`
	CreatedAt time.Time `json:"created_at" db:"created_at"`
}

type OutboxEvent struct {
	ID        string    `json:"id" db:"id"`
	EventType string    `json:"event_type" db:"event_type"`
	Payload   string    `json:"payload" db:"payload"`
	OrderID   string    `json:"order_id" db:"order_id"`
	CreatedAt time.Time `json:"created_at" db:"created_at"`
}

type SagaStep struct {
	Name    string
	Execute func(orderID string) error
	Compensate func(orderID string) error
}
