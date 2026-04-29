package main

import (
	"encoding/json"
	"log/slog"
	"time"
)

type EventListener struct {
	repo *Repository
}

func NewEventListener(repo *Repository) *EventListener {
	return &EventListener{repo: repo}
}

func (l *EventListener) Start() {
	ticker := time.NewTicker(1 * time.Second)
	defer ticker.Stop()

	slog.Info("event listener started, polling outbox")

	for range ticker.C {
		events, err := l.repo.GetPendingOutboxEvents(10)
		if err != nil {
			slog.Error("failed to get outbox events", "error", err)
			continue
		}

		for _, event := range events {
			l.processEvent(event)
		}
	}
}

func (l *EventListener) processEvent(event OutboxEvent) {
	slog.Info("processing outbox event", "id", event.ID, "type", event.EventType)

	var payload map[string]string
	if err := json.Unmarshal([]byte(event.Payload), &payload); err != nil {
		slog.Error("failed to unmarshal payload", "error", err)
		return
	}

	slog.Info("event dispatched",
		"orderID", event.OrderID,
		"type", event.EventType,
		"step", payload["step"],
	)

	if err := l.repo.DeleteOutboxEvent(event.ID); err != nil {
		slog.Error("failed to delete outbox event", "id", event.ID, "error", err)
		return
	}

	slog.Info("outbox event processed and deleted", "id", event.ID)
}
