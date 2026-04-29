package com.example.tracing.service;

import io.opentelemetry.api.OpenTelemetry;
import io.opentelemetry.api.trace.Span;
import io.opentelemetry.api.trace.Tracer;
import io.opentelemetry.context.Scope;
import jakarta.annotation.PostConstruct;
import jakarta.annotation.Nonnull;
import jakarta.annotation.Nullable;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;

import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;

@Service
@RequiredArgsConstructor
@Slf4j
public class OrderService {

    private final OpenTelemetry openTelemetry;
    private final PaymentService paymentService;
    private final NotificationService notificationService;
    private final ConcurrentHashMap<String, Map<String, Object>> orders = new ConcurrentHashMap<>();
    private Tracer tracer;

    @PostConstruct
    public void init() {
        tracer = openTelemetry.getTracer("order-service", "1.0.0");
    }

    public Map<String, Object> createOrder(Map<String, Object> request) {
        Span span = tracer.spanBuilder("createOrder").startSpan();
        try (Scope scope = span.makeCurrent()) {
            span.setAttribute("order.item", request.getOrDefault("item", "unknown").toString());
            span.setAttribute("order.quantity", request.getOrDefault("quantity", 1).toString());

            String orderId = UUID.randomUUID().toString();
            span.setAttribute("order.id", orderId);

            Map<String, Object> order = Map.of(
                "orderId", orderId,
                "item", request.getOrDefault("item", "default"),
                "quantity", request.getOrDefault("quantity", 1),
                "status", "PROCESSING"
            );

            boolean paymentSuccess = paymentService.processPayment(orderId, 100.0);
            span.setAttribute("payment.success", paymentSuccess);

            if (paymentSuccess) {
                order = Map.of(
                    "orderId", orderId,
                    "item", request.getOrDefault("item", "default"),
                    "quantity", request.getOrDefault("quantity", 1),
                    "status", "COMPLETED"
                );
                orders.put(orderId, order);

                notificationService.sendNotification(orderId, "Order completed");
            }

            span.setStatus(io.opentelemetry.api.trace.StatusCode.OK, "Order created");
            return order;
        } catch (Exception e) {
            span.recordException(e);
            span.setStatus(io.opentelemetry.api.trace.StatusCode.ERROR, e.getMessage());
            throw e;
        } finally {
            span.end();
        }
    }

    @Nullable
    public Map<String, Object> getOrder(String orderId) {
        Span span = tracer.spanBuilder("getOrder").startSpan();
        try (Scope scope = span.makeCurrent()) {
            span.setAttribute("order.id", orderId);
            Map<String, Object> order = orders.get(orderId);
            span.setAttribute("order.found", order != null);
            return order;
        } finally {
            span.end();
        }
    }
}
