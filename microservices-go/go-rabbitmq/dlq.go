package main

import (
	"context"
	"encoding/json"
	"fmt"
	"log/slog"

	amqp "github.com/rabbitmq/amqp091-go"
)

type DLQConsumer struct {
	conn    *amqp.Connection
	channel *amqp.Channel
	config  Config
}

func NewDLQConsumer(config Config) (*DLQConsumer, error) {
	conn, err := amqp.Dial(config.AMQPURL)
	if err != nil {
		return nil, fmt.Errorf("failed to connect to RabbitMQ: %w", err)
	}

	ch, err := conn.Channel()
	if err != nil {
		conn.Close()
		return nil, fmt.Errorf("failed to open channel: %w", err)
	}

	err = ch.ExchangeDeclare(
		config.DLXExchange,
		"topic",
		true,
		false,
		false,
		false,
		nil,
	)
	if err != nil {
		ch.Close()
		conn.Close()
		return nil, fmt.Errorf("failed to declare DLX exchange: %w", err)
	}

	_, err = ch.QueueDeclare(
		config.DLXQueue,
		true,
		false,
		false,
		false,
		nil,
	)
	if err != nil {
		ch.Close()
		conn.Close()
		return nil, fmt.Errorf("failed to declare DLQ queue: %w", err)
	}

	err = ch.QueueBind(config.DLXQueue, config.DLXRoutingKey, config.DLXExchange, false, nil)
	if err != nil {
		ch.Close()
		conn.Close()
		return nil, fmt.Errorf("failed to bind DLQ: %w", err)
	}

	return &DLQConsumer{
		conn:    conn,
		channel: ch,
		config:  config,
	}, nil
}

func (d *DLQConsumer) Start(ctx context.Context) error {
	msgs, err := d.channel.Consume(
		d.config.DLXQueue,
		"",
		true,
		false,
		false,
		false,
		nil,
	)
	if err != nil {
		return fmt.Errorf("failed to consume DLQ: %w", err)
	}

	slog.Info("DLQ consumer started", "queue", d.config.DLXQueue)

	for {
		select {
		case <-ctx.Done():
			return nil
		case msg, ok := <-msgs:
			if !ok {
				return nil
			}

			var event MessageEvent
			if err := json.Unmarshal(msg.Body, &event); err != nil {
				slog.Error("DLQ: failed to unmarshal", "error", err)
				continue
			}

			slog.Warn("dead letter consumed",
				"content", event.Content,
				"reason", "message rejected or expired",
			)
		}
	}
}

func (d *DLQConsumer) Close() {
	d.channel.Close()
	d.conn.Close()
	slog.Info("DLQ consumer connection closed")
}
