package main

import (
	"fmt"
	"log/slog"
	"math/rand"
	"sync"
	"sync/atomic"
	"time"
)

var eventTypes = []string{"order", "payment", "shipping", "notification"}
var messages = []string{
	"Order placed successfully",
	"Payment processed",
	"Item shipped",
	"Delivery confirmed",
	"New notification received",
	"Order updated",
	"Payment failed - retrying",
	"Shipment delayed",
}

type EventService struct {
	events  []Event
	mu      sync.RWMutex
	maxSize int
	counter atomic.Int64
}

func NewEventService(maxSize int) *EventService {
	es := &EventService{
		events:  make([]Event, 0),
		maxSize: maxSize,
	}
	go es.produceEvents()
	return es
}

func (es *EventService) produceEvents() {
	ticker := time.NewTicker(2 * time.Second)
	defer ticker.Stop()

	for range ticker.C {
		es.mu.Lock()
		id := es.counter.Add(1)
		event := Event{
			ID:        fmt.Sprintf("evt-%d", id),
			Type:      eventTypes[rand.Intn(len(eventTypes))],
			Message:   messages[rand.Intn(len(messages))],
			Timestamp: time.Now().UnixMilli(),
		}
		es.events = append(es.events, event)
		if len(es.events) > es.maxSize {
			es.events = es.events[len(es.events)-es.maxSize:]
		}
		es.mu.Unlock()
		slog.Info("event produced", "id", event.ID, "type", event.Type)
	}
}

func (es *EventService) GetAll() []Event {
	es.mu.RLock()
	defer es.mu.RUnlock()
	result := make([]Event, len(es.events))
	copy(result, es.events)
	return result
}

func (es *EventService) GetByType(eventType string) []Event {
	es.mu.RLock()
	defer es.mu.RUnlock()
	result := make([]Event, 0)
	for _, e := range es.events {
		if e.Type == eventType {
			result = append(result, e)
		}
	}
	return result
}

func (es *EventService) Count() int {
	es.mu.RLock()
	defer es.mu.RUnlock()
	return len(es.events)
}

func (es *EventService) Subscribe() chan Event {
	ch := make(chan Event, 100)
	go func() {
		es.mu.RLock()
		for _, e := range es.events {
			select {
			case ch <- e:
			default:
				slog.Warn("subscriber buffer full, dropping event", "id", e.ID)
			}
		}
		es.mu.RUnlock()
	}()
	return ch
}

func (es *EventService) SubscribeFiltered(eventType string) chan Event {
	ch := make(chan Event, 100)
	go func() {
		es.mu.RLock()
		for _, e := range es.events {
			if e.Type == eventType {
				select {
				case ch <- e:
				default:
				}
			}
		}
		es.mu.RUnlock()
	}()
	return ch
}
