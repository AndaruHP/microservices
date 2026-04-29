package com.example.saga.controller;

import com.example.saga.model.Order;
import com.example.saga.service.SagaService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.math.BigDecimal;
import java.util.Map;

@RestController
@RequestMapping("/orders")
@RequiredArgsConstructor
public class OrderController {

    private final SagaService sagaService;

    @PostMapping
    public ResponseEntity<Map<String, String>> createOrder(@RequestBody Map<String, Object> request) {
        try {
            Order order = sagaService.createOrder(
                (String) request.get("customer"),
                (String) request.get("item"),
                (int) request.getOrDefault("quantity", 1),
                new BigDecimal(request.getOrDefault("totalAmount", "100").toString())
            );
            return ResponseEntity.ok(Map.of(
                "orderId", order.getOrderId(),
                "status", order.getStatus().name()
            ));
        } catch (Exception e) {
            return ResponseEntity.internalServerError()
                .body(Map.of("error", e.getMessage()));
        }
    }

    @GetMapping("/{orderId}")
    public ResponseEntity<Map<String, String>> getOrder(@PathVariable String orderId) {
        return sagaService.getOrder(orderId).map(order ->
            ResponseEntity.ok(Map.of(
                "orderId", order.getOrderId(),
                "status", order.getStatus().name(),
                "customer", order.getCustomer(),
                "item", order.getItem()
            ))
        ).orElse(ResponseEntity.notFound().build());
    }
}
