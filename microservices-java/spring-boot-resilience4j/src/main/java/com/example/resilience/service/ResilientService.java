package com.example.resilience.service;

import io.github.resilience4j.bulkhead.annotation.Bulkhead;
import io.github.resilience4j.circuitbreaker.annotation.CircuitBreaker;
import io.github.resilience4j.ratelimiter.annotation.RateLimiter;
import io.github.resilience4j.retry.annotation.Retry;
import io.github.resilience4j.timelimiter.annotation.TimeLimiter;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;

import java.util.concurrent.CompletableFuture;

@Service
@RequiredArgsConstructor
@Slf4j
public class ResilientService {

    private final ExternalService externalService;

    @CircuitBreaker(name = "externalService", fallbackMethod = "circuitBreakerFallback")
    @Retry(name = "externalService", fallbackMethod = "retryFallback")
    public String callWithCircuitBreaker(String input) {
        return externalService.call(input);
    }

    @Bulkhead(name = "bulkheadService", type = Bulkhead.Type.SEMAPHORE)
    public String callWithBulkhead(String input) {
        return externalService.call(input);
    }

    @RateLimiter(name = "rateLimiterService", fallbackMethod = "rateLimiterFallback")
    public String callWithRateLimiter(String input) {
        return externalService.call(input);
    }

    @TimeLimiter(name = "externalService", fallbackMethod = "timeLimiterFallback")
    public CompletableFuture<String> callWithTimeLimiter(String input) {
        return CompletableFuture.supplyAsync(() -> externalService.call(input));
    }

    public String circuitBreakerFallback(String input, Throwable e) {
        log.warn("Circuit breaker fallback for input: {}", input);
        return "Circuit breaker fallback: " + input;
    }

    public String retryFallback(String input, Throwable e) {
        log.warn("Retry fallback for input: {}", input);
        return "Retry fallback: " + input;
    }

    public String rateLimiterFallback(String input, Throwable e) {
        log.warn("Rate limiter fallback for input: {}", input);
        return "Rate limiter fallback: " + input;
    }

    public CompletableFuture<String> timeLimiterFallback(String input, Throwable e) {
        log.warn("Time limiter fallback for input: {}", input);
        return CompletableFuture.completedFuture("Time limiter fallback: " + input);
    }
}
