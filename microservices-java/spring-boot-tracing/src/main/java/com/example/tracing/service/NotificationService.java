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
public class NotificationService {

    private final OpenTelemetry openTelemetry;
    private Tracer tracer;

    @PostConstruct
    public void init() {
        tracer = openTelemetry.getTracer("notification-service", "1.0.0");
    }

    public void sendNotification(String orderId, String message) {
        Span span = tracer.spanBuilder("sendNotification").startSpan();
        try (Scope scope = span.makeCurrent()) {
            span.setAttribute("notification.orderId", orderId);
            span.setAttribute("notification.message", message);

            log.info("Sending notification for order {}: {}", orderId, message);

            try {
                // Simulated latency
                Thread.sleep(50);
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }

            span.setStatus(io.opentelemetry.api.trace.StatusCode.OK, "Notification sent");
        } catch (Exception e) {
            span.recordException(e);
            span.setStatus(io.opentelemetry.api.trace.StatusCode.ERROR, e.getMessage());
            throw e;
        } finally {
            span.end();
        }
    }
}
