package com.example.kafka.controller;

import com.example.kafka.model.OrderEvent;
import com.example.kafka.producer.OrderEventProducer;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.kafka.support.SendResult;
import org.springframework.web.bind.annotation.*;

import java.time.Instant;
import java.util.Map;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;

@RestController
@RequestMapping("/orders")
@RequiredArgsConstructor
public class OrderController {
    private final OrderEventProducer producer;

    @PostMapping
    public ResponseEntity<Map<String, String>> createOrder(@RequestBody Map<String, String> request) {
        String orderId = UUID.randomUUID().toString();
        OrderEvent event = new OrderEvent(
            orderId,
            "ORDER_CREATED",
            Instant.now(),
            request.getOrDefault("item", "default-item")
        );
        try {
            CompletableFuture<SendResult<String, OrderEvent>> future = producer.send(event);
            SendResult<String, OrderEvent> result = future.get();
            if (result != null) {
                return ResponseEntity.ok(Map.of("orderId", orderId, "status", "sent"));
            }
        } catch (Exception e) {
            return ResponseEntity.internalServerError()
                    .body(Map.of("orderId", orderId, "status", "failed: " + e.getMessage()));
        }
        return ResponseEntity.internalServerError()
                .body(Map.of("orderId", orderId, "status", "failed"));
    }
}
