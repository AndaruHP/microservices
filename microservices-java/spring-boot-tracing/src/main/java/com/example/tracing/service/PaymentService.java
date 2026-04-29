package com.example.tracing.service;

import io.opentelemetry.api.OpenTelemetry;
import io.opentelemetry.api.trace.Span;
import io.opentelemetry.api.trace.Tracer;
import io.opentelemetry.context.Scope;
import jakarta.annotation.PostConstruct;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;

@Service
@RequiredArgsConstructor
@Slf4j
public class PaymentService {

    private final OpenTelemetry openTelemetry;
    private Tracer tracer;
    private boolean shouldFail = false;

    public void setShouldFail(boolean shouldFail) {
        this.shouldFail = shouldFail;
    }

    @PostConstruct
    public void init() {
        tracer = openTelemetry.getTracer("payment-service", "1.0.0");
    }

    public boolean processPayment(String orderId, double amount) {
        Span span = tracer.spanBuilder("processPayment").startSpan();
        try (Scope scope = span.makeCurrent()) {
            span.setAttribute("payment.orderId", orderId);
            span.setAttribute("payment.amount", amount);

            log.info("Processing payment for order: {}, amount: {}", orderId, amount);

            if (shouldFail) {
                throw new RuntimeException("Payment processing failed");
            }

            try {
                // Simulated latency
                Thread.sleep(100);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }

            span.setStatus(io.opentelemetry.api.trace.StatusCode.OK, "Payment processed");
            return true;
        } catch (Exception e) {
            span.recordException(e);
            span.setStatus(io.opentelemetry.api.trace.StatusCode.ERROR, e.getMessage());
            throw e;
        } finally {
            span.end();
        }
    }
}
