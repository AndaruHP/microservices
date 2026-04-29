package main

import (
	"context"
	"fmt"
	"log/slog"
	"time"
)

type SagaService struct {
	repo          *Repository
	outboxService *OutboxService
	steps         []SagaStep
}

func NewSagaService(repo *Repository, outbox *OutboxService) *SagaService {
	return &SagaService{
		repo:          repo,
		outboxService: outbox,
		steps: []SagaStep{
			{
				Name: "approve",
				Execute: func(orderID string) error {
					slog.Info("saga step: approve", "orderID", orderID)
					return repo.UpdateOrderStatus(orderID, "approved")
				},
				Compensate: func(orderID string) error {
					slog.Info("saga compensate: approve", "orderID", orderID)
					return repo.UpdateOrderStatus(orderID, "approval_reversed")
				},
			},
			{
				Name: "pay",
				Execute: func(orderID string) error {
					slog.Info("saga step: pay", "orderID", orderID)
					return repo.UpdateOrderStatus(orderID, "paid")
				},
				Compensate: func(orderID string) error {
					slog.Info("saga compensate: pay", "orderID", orderID)
					return repo.UpdateOrderStatus(orderID, "payment_reversed")
				},
			},
			{
				Name: "ship",
				Execute: func(orderID string) error {
					slog.Info("saga step: ship", "orderID", orderID)
					return repo.UpdateOrderStatus(orderID, "shipped")
				},
				Compensate: func(orderID string) error {
					slog.Info("saga compensate: ship", "orderID", orderID)
					return repo.UpdateOrderStatus(orderID, "shipping_cancelled")
				},
			},
		},
	}
}

func (s *SagaService) Execute(ctx context.Context, orderID string) error {
	slog.Info("saga started", "orderID", orderID)

	completed := make([]SagaStep, 0)

	for _, step := range s.steps {
		select {
		case <-ctx.Done():
			return ctx.Err()
		default:
		}

		if err := step.Execute(orderID); err != nil {
			slog.Error("saga step failed", "step", step.Name, "error", err)
			s.compensate(ctx, completed, orderID)
			return fmt.Errorf("saga step %s failed: %w", step.Name, err)
		}

		completed = append(completed, step)

		payload := map[string]string{
			"order_id": orderID,
			"step":     step.Name,
		}
		s.outboxService.Publish(orderID, fmt.Sprintf("order_%s", step.Name), payload)

		time.Sleep(100 * time.Millisecond)
	}

	slog.Info("saga completed", "orderID", orderID)
	return nil
}

func (s *SagaService) compensate(ctx context.Context, completed []SagaStep, orderID string) {
	slog.Warn("starting compensation", "orderID", orderID)

	for i := len(completed) - 1; i >= 0; i-- {
		step := completed[i]
		if err := step.Compensate(orderID); err != nil {
			slog.Error("compensation failed", "step", step.Name, "error", err)
		} else {
			slog.Info("compensation executed", "step", step.Name)
		}
	}
}
