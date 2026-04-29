package main

import (
	"fmt"
	"sync"
	"time"
)

type Event struct {
	ID        string
	Aggregate string
	Type      string
	Payload   interface{}
	Timestamp time.Time
}

type EventStore struct {
	mu     sync.RWMutex
	events []Event
}

func NewEventStore() *EventStore {
	return &EventStore{
		events: make([]Event, 0),
	}
}

func (es *EventStore) Append(event Event) {
	es.mu.Lock()
	defer es.mu.Unlock()
	event.ID = fmt.Sprintf("evt-%d", len(es.events)+1)
	event.Timestamp = time.Now()
	es.events = append(es.events, event)
}

func (es *EventStore) GetByAggregate(aggregateID string) []Event {
	es.mu.RLock()
	defer es.mu.RUnlock()
	var result []Event
	for _, e := range es.events {
		if e.Aggregate == aggregateID {
			result = append(result, e)
		}
	}
	return result
}

func (es *EventStore) GetAll() []Event {
	es.mu.RLock()
	defer es.mu.RUnlock()
	result := make([]Event, len(es.events))
	copy(result, es.events)
	return result
}
