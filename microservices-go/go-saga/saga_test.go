package main

import (
	"testing"
)

func TestSagaSteps(t *testing.T) {
	steps := []SagaStep{
		{Name: "approve"},
		{Name: "pay"},
		{Name: "ship"},
	}

	if len(steps) != 3 {
		t.Errorf("expected 3 steps, got %d", len(steps))
	}

	expected := []string{"approve", "pay", "ship"}
	for i, step := range steps {
		if step.Name != expected[i] {
			t.Errorf("step %d: expected %s, got %s", i, expected[i], step.Name)
		}
	}
}

func TestOrderModel(t *testing.T) {
	order := Order{
		ID:       "test-1",
		Customer: "Alice",
		Amount:   99.99,
		Status:   "pending",
	}

	if order.Status != "pending" {
		t.Errorf("expected status 'pending', got '%s'", order.Status)
	}
	if order.Amount != 99.99 {
		t.Errorf("expected amount 99.99, got %f", order.Amount)
	}
}

func TestOutboxEventModel(t *testing.T) {
	event := OutboxEvent{
		ID:        "evt-1",
		EventType: "order_created",
		Payload:   `{"order_id":"1"}`,
		OrderID:   "order-1",
	}

	if event.EventType != "order_created" {
		t.Errorf("expected type 'order_created', got '%s'", event.EventType)
	}
}
