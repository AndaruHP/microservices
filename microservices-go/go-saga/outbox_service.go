package main

import (
	"encoding/json"
	"fmt"
	"log/slog"
	"time"

	"github.com/google/uuid"
)

type OutboxService struct {
	repo *Repository
}

func NewOutboxService(repo *Repository) *OutboxService {
	return &OutboxService{repo: repo}
}

func (s *OutboxService) Publish(orderID, eventType string, payload interface{}) error {
	data, err := json.Marshal(payload)
	if err != nil {
		return fmt.Errorf("marshal payload: %w", err)
	}

	event := &OutboxEvent{
		ID:        uuid.New().String(),
		EventType: eventType,
		Payload:   string(data),
		OrderID:   orderID,
		CreatedAt: time.Now(),
	}

	if err := s.repo.InsertOutbox(event); err != nil {
		return fmt.Errorf("insert outbox: %w", err)
	}

	slog.Info("outbox event published", "id", event.ID, "type", eventType, "orderID", orderID)
	return nil
}
