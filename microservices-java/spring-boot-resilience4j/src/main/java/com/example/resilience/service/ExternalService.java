package com.example.resilience.service;

import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;

import java.util.concurrent.atomic.AtomicInteger;

@Service
@Slf4j
public class ExternalService {

    private final AtomicInteger callCount = new AtomicInteger(0);
    private boolean shouldFail = false;

    public String call(String input) {
        int count = callCount.incrementAndGet();
        if (shouldFail && count < 5) {
            log.warn("External service call failed (attempt {})", count);
            throw new RuntimeException("External service unavailable");
        }
        log.info("External service call succeeded (attempt {})", count);
        return "Response from external service: " + input;
    }

    public void setShouldFail(boolean shouldFail) {
        this.shouldFail = shouldFail;
        this.callCount.set(0);
    }

    public int getCallCount() {
        return callCount.get();
    }
}
