package com.example.observability.service;

import io.micrometer.core.instrument.Counter;
import io.micrometer.core.instrument.MeterRegistry;
import io.micrometer.core.instrument.Timer;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

@Service
@Slf4j
public class MetricsService {

    private final MeterRegistry registry;
    private final Counter requestCounter;
    private final Counter errorCounter;
    private final Timer requestTimer;
    private final AtomicInteger activeRequests;
    private final List<Double> responseTimes;

    public MetricsService(MeterRegistry registry) {
        this.registry = registry;
        this.requestCounter = Counter.builder("http.requests.total")
            .description("Total HTTP requests")
            .register(registry);

        this.errorCounter = Counter.builder("http.errors.total")
            .description("Total HTTP errors")
            .register(registry);

        this.requestTimer = Timer.builder("http.request.duration")
            .description("HTTP request duration")
            .publishPercentiles(0.5, 0.95, 0.99)
            .register(registry);

        this.activeRequests = registry.gauge("http.active.requests", new AtomicInteger(0));
        this.responseTimes = new ArrayList<>();
        registry.gauge("http.response.times.size", responseTimes, List::size);
    }

    public void recordRequest(String endpoint, String method, String status) {
        requestCounter.increment();
        activeRequests.incrementAndGet();
        Counter.builder("http.requests.by.endpoint")
            .tag("endpoint", endpoint)
            .tag("method", method)
            .tag("status", status)
            .register(registry)
            .increment();
    }

    public void recordError() {
        errorCounter.increment();
    }

    public Timer.Sample startTimer() {
        return Timer.start();
    }

    public void stopTimer(Timer.Sample sample) {
        sample.stop(requestTimer);
        activeRequests.decrementAndGet();
    }

    public int getActiveRequests() {
        return activeRequests.get();
    }
}
