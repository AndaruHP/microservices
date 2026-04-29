package main

import (
	"database/sql"
	"fmt"
	"log/slog"
	"time"

	_ "github.com/lib/pq"
)

type Repository struct {
	db *sql.DB
}

func NewRepository(dsn string) (*Repository, error) {
	db, err := sql.Open("postgres", dsn)
	if err != nil {
		return nil, fmt.Errorf("open db: %w", err)
	}

	db.SetMaxOpenConns(25)
	db.SetMaxIdleConns(5)
	db.SetConnMaxLifetime(5 * time.Minute)

	if err := db.Ping(); err != nil {
		return nil, fmt.Errorf("ping db: %w", err)
	}

	r := &Repository{db: db}
	if err := r.migrate(); err != nil {
		return nil, fmt.Errorf("migrate: %w", err)
	}

	return r, nil
}

func (r *Repository) migrate() error {
	schema := `
	CREATE TABLE IF NOT EXISTS orders (
		id VARCHAR(36) PRIMARY KEY,
		customer VARCHAR(255) NOT NULL,
		amount DECIMAL(10,2) NOT NULL,
		status VARCHAR(50) NOT NULL DEFAULT 'pending',
		created_at TIMESTAMP NOT NULL DEFAULT NOW()
	);

	CREATE TABLE IF NOT EXISTS outbox_events (
		id VARCHAR(36) PRIMARY KEY,
		event_type VARCHAR(100) NOT NULL,
		payload TEXT NOT NULL,
		order_id VARCHAR(36) NOT NULL REFERENCES orders(id),
		created_at TIMESTAMP NOT NULL DEFAULT NOW()
	);

	CREATE INDEX IF NOT EXISTS idx_outbox_events_created ON outbox_events(created_at);
	`
	_, err := r.db.Exec(schema)
	if err != nil {
		return fmt.Errorf("exec schema: %w", err)
	}
	slog.Info("database schema migrated")
	return nil
}

func (r *Repository) CreateOrder(order *Order) error {
	query := `INSERT INTO orders (id, customer, amount, status, created_at) VALUES ($1, $2, $3, $4, $5)`
	_, err := r.db.Exec(query, order.ID, order.Customer, order.Amount, order.Status, order.CreatedAt)
	if err != nil {
		return fmt.Errorf("create order: %w", err)
	}
	return nil
}

func (r *Repository) GetOrder(id string) (*Order, error) {
	query := `SELECT id, customer, amount, status, created_at FROM orders WHERE id = $1`
	order := &Order{}
	err := r.db.QueryRow(query, id).Scan(&order.ID, &order.Customer, &order.Amount, &order.Status, &order.CreatedAt)
	if err != nil {
		return nil, fmt.Errorf("get order: %w", err)
	}
	return order, nil
}

func (r *Repository) UpdateOrderStatus(id, status string) error {
	query := `UPDATE orders SET status = $1 WHERE id = $2`
	_, err := r.db.Exec(query, status, id)
	if err != nil {
		return fmt.Errorf("update order status: %w", err)
	}
	return nil
}

func (r *Repository) InsertOutbox(event *OutboxEvent) error {
	query := `INSERT INTO outbox_events (id, event_type, payload, order_id, created_at) VALUES ($1, $2, $3, $4, $5)`
	_, err := r.db.Exec(query, event.ID, event.EventType, event.Payload, event.OrderID, event.CreatedAt)
	if err != nil {
		return fmt.Errorf("insert outbox: %w", err)
	}
	return nil
}

func (r *Repository) GetPendingOutboxEvents(limit int) ([]OutboxEvent, error) {
	query := `SELECT id, event_type, payload, order_id, created_at FROM outbox_events ORDER BY created_at LIMIT $1`
	rows, err := r.db.Query(query, limit)
	if err != nil {
		return nil, fmt.Errorf("get outbox events: %w", err)
	}
	defer rows.Close()

	events := make([]OutboxEvent, 0)
	for rows.Next() {
		var e OutboxEvent
		if err := rows.Scan(&e.ID, &e.EventType, &e.Payload, &e.OrderID, &e.CreatedAt); err != nil {
			return nil, fmt.Errorf("scan outbox event: %w", err)
		}
		events = append(events, e)
	}
	return events, nil
}

func (r *Repository) DeleteOutboxEvent(id string) error {
	query := `DELETE FROM outbox_events WHERE id = $1`
	_, err := r.db.Exec(query, id)
	if err != nil {
		return fmt.Errorf("delete outbox event: %w", err)
	}
	return nil
}

func (r *Repository) Close() error {
	return r.db.Close()
}
