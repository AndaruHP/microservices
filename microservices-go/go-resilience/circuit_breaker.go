package main

import (
	"sync"
	"time"

	"github.com/sony/gobreaker"
)

type CircuitBreakerService struct {
	breaker *gobreaker.CircuitBreaker
}

func NewCircuitBreakerService() *CircuitBreakerService {
	st := gobreaker.Settings{
		Name:        "external-service",
		MaxRequests: 3,
		Interval:    60 * time.Second,
		Timeout:     30 * time.Second,
		ReadyToTrip: func(counts gobreaker.Counts) bool {
			failureRatio := float64(counts.TotalFailures) / float64(counts.Requests)
			return counts.Requests >= 3 && failureRatio >= 0.6
		},
	}

	return &CircuitBreakerService{
		breaker: gobreaker.NewCircuitBreaker(st),
	}
}

func (cbs *CircuitBreakerService) Execute(fn func() (interface{}, error)) (interface{}, error) {
	return cbs.breaker.Execute(fn)
}

func (cbs *CircuitBreakerService) State() string {
	return cbs.breaker.State().String()
}

type BulkheadService struct {
	semaphore chan struct{}
	mu        sync.Mutex
}

func NewBulkheadService(maxConcurrency int) *BulkheadService {
	return &BulkheadService{
		semaphore: make(chan struct{}, maxConcurrency),
	}
}

func (bs *BulkheadService) Execute(fn func()) error {
	select {
	case bs.semaphore <- struct{}{}:
		defer func() { <-bs.semaphore }()
		fn()
		return nil
	default:
		return ErrBulkheadFull
	}
}

func (bs *BulkheadService) AvailableSlots() int {
	return cap(bs.semaphore) - len(bs.semaphore)
}

type SimpleRateLimiter struct {
	mu       sync.Mutex
	tokens   int
	maxTokens int
	refillRate time.Duration
	lastRefill time.Time
}

func NewSimpleRateLimiter(maxTokens int, refillRate time.Duration) *SimpleRateLimiter {
	return &SimpleRateLimiter{
		tokens:    maxTokens,
		maxTokens: maxTokens,
		refillRate: refillRate,
		lastRefill: time.Now(),
	}
}

func (srl *SimpleRateLimiter) Allow() bool {
	srl.mu.Lock()
	defer srl.mu.Unlock()

	now := time.Now()
	elapsed := now.Sub(srl.lastRefill)
	tokensToAdd := int(elapsed / srl.refillRate)

	if tokensToAdd > 0 {
		srl.tokens += tokensToAdd
		if srl.tokens > srl.maxTokens {
			srl.tokens = srl.maxTokens
		}
		srl.lastRefill = now
	}

	if srl.tokens <= 0 {
		return false
	}

	srl.tokens--
	return true
}

type TimeLimiter struct {
	timeout time.Duration
}

func NewTimeLimiter(timeout time.Duration) *TimeLimiter {
	return &TimeLimiter{timeout: timeout}
}

func (tl *TimeLimiter) Execute(fn func() (interface{}, error)) (interface{}, error) {
	resultCh := make(chan interface{}, 1)
	errCh := make(chan error, 1)

	go func() {
		result, err := fn()
		if err != nil {
			errCh <- err
			return
		}
		resultCh <- result
	}()

	select {
	case result := <-resultCh:
		return result, nil
	case err := <-errCh:
		return nil, err
	case <-time.After(tl.timeout):
		return nil, ErrTimeout
	}
}
