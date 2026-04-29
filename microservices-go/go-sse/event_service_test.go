package main

import (
	"testing"
	"time"
)

func TestEventServiceProduce(t *testing.T) {
	es := NewEventService(100)
	time.Sleep(3 * time.Second)

	count := es.Count()
	if count == 0 {
		t.Error("expected events to be produced")
	}
}

func TestEventServiceGetAll(t *testing.T) {
	es := NewEventService(100)
	time.Sleep(3 * time.Second)

	events := es.GetAll()
	if len(events) == 0 {
		t.Error("expected events")
	}
}

func TestEventServiceGetByType(t *testing.T) {
	es := NewEventService(100)
	time.Sleep(5 * time.Second)

	for _, et := range eventTypes {
		events := es.GetByType(et)
		_ = events
	}
}

func TestEventServiceCount(t *testing.T) {
	es := NewEventService(100)
	time.Sleep(3 * time.Second)

	count := es.Count()
	if count == 0 {
		t.Error("expected count > 0")
	}
}

func TestEventServiceMaxSize(t *testing.T) {
	maxSize := 10
	es := NewEventService(maxSize)
	time.Sleep(25 * time.Second)

	events := es.GetAll()
	if len(events) > maxSize {
		t.Errorf("expected max %d events, got %d", maxSize, len(events))
	}
}
