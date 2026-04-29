package main

import (
	"fmt"
	"sync"
	"testing"
	"time"

	"github.com/sony/gobreaker"
)

func TestCircuitBreakerStates(t *testing.T) {
	st := gobreaker.Settings{
		Name:        "test",
		MaxRequests: 3,
		Interval:    60 * time.Second,
		Timeout:     30 * time.Second,
		ReadyToTrip: func(counts gobreaker.Counts) bool {
			return counts.Requests >= 3 && float64(counts.TotalFailures)/float64(counts.Requests) >= 0.6
		},
	}
	cb := gobreaker.NewCircuitBreaker(st)

	_, err := cb.Execute(func() (interface{}, error) {
		return "ok", nil
	})
	if err != nil {
		t.Errorf("expected no error, got %v", err)
	}
	if cb.State().String() != "closed" {
		t.Errorf("expected closed state, got %s", cb.State().String())
	}
}

func TestBulkheadService(t *testing.T) {
	bs := NewBulkheadService(1)
	var wg sync.WaitGroup
	started := make(chan bool)

	wg.Add(1)
	go func() {
		defer wg.Done()
		bs.Execute(func() {
			close(started)
			time.Sleep(200 * time.Millisecond)
		})
	}()

	<-started
	time.Sleep(10 * time.Millisecond)

	err := bs.Execute(func() {
		t.Error("should not run")
	})
	if err != ErrBulkheadFull {
		t.Errorf("expected bulkhead full error, got %v", err)
	}

	wg.Wait()
}

func TestSimpleRateLimiter(t *testing.T) {
	rl := NewSimpleRateLimiter(3, time.Second)

	if !rl.Allow() {
		t.Error("expected first request to be allowed")
	}
	if !rl.Allow() {
		t.Error("expected second request to be allowed")
	}
	if !rl.Allow() {
		t.Error("expected third request to be allowed")
	}
	if rl.Allow() {
		t.Error("expected fourth request to be denied")
	}
}

func TestTimeLimiter(t *testing.T) {
	tl := NewTimeLimiter(200 * time.Millisecond)

	result, err := tl.Execute(func() (interface{}, error) {
		time.Sleep(50 * time.Millisecond)
		return "done", nil
	})
	if err != nil {
		t.Errorf("expected no error, got %v", err)
	}
	if result.(string) != "done" {
		t.Errorf("expected 'done', got %v", result)
	}
}

func TestTimeLimiterTimeout(t *testing.T) {
	tl := NewTimeLimiter(50 * time.Millisecond)

	_, err := tl.Execute(func() (interface{}, error) {
		time.Sleep(200 * time.Millisecond)
		return "done", nil
	})
	if err != ErrTimeout {
		t.Errorf("expected timeout error, got %v", err)
	}
}

func TestRetryService(t *testing.T) {
	rs := NewRetryService(3, 10*time.Millisecond)
	attempts := 0

	err := rs.Execute(func() error {
		attempts++
		if attempts < 3 {
			return fmt.Errorf("attempt %d failed", attempts)
		}
		return nil
	})

	if err != nil {
		t.Errorf("expected no error after retries, got %v", err)
	}
	if attempts != 3 {
		t.Errorf("expected 3 attempts, got %d", attempts)
	}
}

func TestRetryServiceMaxRetries(t *testing.T) {
	rs := NewRetryService(2, 10*time.Millisecond)
	attempts := 0

	err := rs.Execute(func() error {
		attempts++
		return fmt.Errorf("always fails")
	})

	if err == nil {
		t.Error("expected error after max retries")
	}
	if attempts != 3 {
		t.Errorf("expected 3 attempts (maxRetries+1), got %d", attempts)
	}
}

func TestExternalService(t *testing.T) {
	es := NewExternalService()

	result, err := es.Call()
	if err != nil {
		t.Errorf("expected no error, got %v", err)
	}
	if result == "" {
		t.Error("expected non-empty result")
	}

	es.SetShouldFail(true)
	_, err = es.Call()
	if err == nil {
		t.Error("expected error when service is failing")
	}

	es.SetShouldFail(false)
	count := es.GetCallCount()
	if count < 2 {
		t.Errorf("expected at least 2 calls, got %d", count)
	}
}
