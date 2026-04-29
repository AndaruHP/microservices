package com.example.observability.service;

import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;

import java.util.Map;
import java.util.UUID;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicInteger;

@Service
@RequiredArgsConstructor
@Slf4j
public class OrderService {

    private final MetricsService metricsService;
    private final ConcurrentHashMap<String, Map<String, Object>> orders = new ConcurrentHashMap<>();
    private final AtomicInteger orderCount = new AtomicInteger(0);

    public Map<String, Object> createOrder(Map<String, Object> request) {
        var sample = metricsService.startTimer();
        metricsService.recordRequest("/orders", "POST", "200");

        try {
            String orderId = UUID.randomUUID().toString();
            orders.put(orderId, Map.of(
                "orderId", orderId,
                "item", request.getOrDefault("item", "default"),
                "quantity", request.getOrDefault("quantity", 1),
                "status", "CREATED"
            ));
            orderCount.incrementAndGet();
            log.info("Order created: {}", orderId);
            return orders.get(orderId);
        } catch (Exception e) {
            metricsService.recordError();
            throw e;
        } finally {
            metricsService.stopTimer(sample);
        }
    }

    public Map<String, Object> getOrder(String orderId) {
        return orders.get(orderId);
    }

    public int getOrderCount() {
        return orderCount.get();
    }
}
