package main

import (
	"errors"
	"fmt"
	"math/rand"
	"sync/atomic"
	"time"
)

var (
	ErrBulkheadFull = errors.New("bulkhead: max concurrency reached")
	ErrTimeout      = errors.New("time limiter: operation timed out")
	ErrMaxRetries   = errors.New("retry: max retries exceeded")
)

type ExternalService struct {
	shouldFail atomic.Bool
	callCount  atomic.Int64
}

func NewExternalService() *ExternalService {
	return &ExternalService{}
}

func (es *ExternalService) Call() (string, error) {
	es.callCount.Add(1)

	if es.shouldFail.Load() {
		return "", fmt.Errorf("external service error: simulated failure (call #%d)", es.callCount.Load())
	}

	latency := time.Duration(rand.Intn(200)+50) * time.Millisecond
	time.Sleep(latency)

	return fmt.Sprintf("success from external service (call #%d)", es.callCount.Load()), nil
}

func (es *ExternalService) SetShouldFail(fail bool) {
	es.shouldFail.Store(fail)
}

func (es *ExternalService) GetCallCount() int64 {
	return es.callCount.Load()
}

type RetryService struct {
	maxRetries int
	baseDelay  time.Duration
}

func NewRetryService(maxRetries int, baseDelay time.Duration) *RetryService {
	return &RetryService{
		maxRetries: maxRetries,
		baseDelay:  baseDelay,
	}
}

func (rs *RetryService) Execute(fn func() error) error {
	var lastErr error

	for attempt := 0; attempt <= rs.maxRetries; attempt++ {
		if attempt > 0 {
			delay := rs.baseDelay * time.Duration(1<<uint(attempt-1))
			time.Sleep(delay)
		}

		lastErr = fn()
		if lastErr == nil {
			return nil
		}
	}

	return fmt.Errorf("%w: last error was %v", ErrMaxRetries, lastErr)
}
