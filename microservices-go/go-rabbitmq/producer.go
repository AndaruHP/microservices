package main

import (
	"context"
	"encoding/json"
	"fmt"
	"log/slog"
	"time"

	amqp "github.com/rabbitmq/amqp091-go"
)

type Producer struct {
	conn    *amqp.Connection
	channel *amqp.Channel
	config  Config
}

func NewProducer(config Config) (*Producer, error) {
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
		config.Exchange,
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
		return nil, fmt.Errorf("failed to declare exchange: %w", err)
	}

	return &Producer{
		conn:    conn,
		channel: ch,
		config:  config,
	}, nil
}

func (p *Producer) Produce(ctx context.Context, msg Message) error {
	event := MessageEvent{
		Content:    msg.Content,
		Timestamp:  time.Now().UnixMilli(),
		RoutingKey: "order.created",
	}

	payload, err := json.Marshal(event)
	if err != nil {
		return fmt.Errorf("failed to marshal message: %w", err)
	}

	select {
	case <-ctx.Done():
		return ctx.Err()
	default:
	}

	err = p.channel.PublishWithContext(ctx,
		p.config.Exchange,
		"order.created",
		false,
		false,
		amqp.Publishing{
			DeliveryMode: amqp.Persistent,
			ContentType:  "application/json",
			Body:         payload,
			Timestamp:    time.Now(),
		},
	)
	if err != nil {
		return fmt.Errorf("failed to publish message: %w", err)
	}

	slog.Info("message published", "content", msg.Content)
	return nil
}

func (p *Producer) Close() {
	p.channel.Close()
	p.conn.Close()
	slog.Info("producer connection closed")
}
