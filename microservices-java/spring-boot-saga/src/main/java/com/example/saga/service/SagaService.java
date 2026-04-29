package com.example.saga.service;

import com.example.saga.event.OrderEvents;
import com.example.saga.model.Order;
import com.example.saga.model.OrderStatus;
import com.example.saga.repository.OrderRepository;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.ObjectMapper;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;

import java.math.BigDecimal;
import java.time.Instant;
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.UUID;
import java.util.function.Supplier;

@Service
@RequiredArgsConstructor
@Slf4j
public class SagaService {

    private final OrderRepository orderRepository;
    private final OutboxService outboxService;
    private final ObjectMapper objectMapper;

    public Order createOrder(String customer, String item, int quantity, BigDecimal totalAmount) {
        String orderId = UUID.randomUUID().toString();

        Order order = new Order();
        order.setOrderId(orderId);
        order.setCustomer(customer);
        order.setItem(item);
        order.setQuantity(quantity);
        order.setTotalAmount(totalAmount);
        order.setStatus(OrderStatus.PENDING);
        order.setCreatedAt(Instant.now());
        outboxService.saveOrder(order);

        List<String> completedSteps = new ArrayList<>();

        try {
            executeStep(
                "approve-order",
                () -> { approveOrder(orderId); completedSteps.add("approve"); return true; },
                completedSteps
            );

            executeStep(
                "process-payment",
                () -> { processPayment(orderId); completedSteps.add("payment"); return true; },
                completedSteps
            );

            executeStep(
                "ship-order",
                () -> { shipOrder(orderId); completedSteps.add("ship"); return true; },
                completedSteps
            );
        } catch (Exception e) {
            compensateAll(orderId, completedSteps);
            throw new RuntimeException("Saga failed: " + e.getMessage(), e);
        }

        return orderRepository.findByOrderId(orderId).orElse(order);
    }

    private void executeStep(String stepName, Supplier<Boolean> action, List<String> completedSteps) {
        try {
            log.info("Executing saga step: {}", stepName);
            if (!action.get()) {
                throw new RuntimeException("Step failed: " + stepName);
            }
        } catch (Exception e) {
            log.error("Saga step failed: {}", stepName, e);
            throw e;
        }
    }

    private void approveOrder(String orderId) {
        Order order = orderRepository.findByOrderId(orderId).orElseThrow();
        order.setStatus(OrderStatus.APPROVED);
        orderRepository.save(order);
        outboxService.saveEvent(OrderEvents.ORDER_APPROVED, buildPayload(orderId));
    }

    private void processPayment(String orderId) {
        Order order = orderRepository.findByOrderId(orderId).orElseThrow();
        order.setStatus(OrderStatus.PAID);
        orderRepository.save(order);
        outboxService.saveEvent(OrderEvents.ORDER_PAID, buildPayload(orderId));
    }

    private void shipOrder(String orderId) {
        Order order = orderRepository.findByOrderId(orderId).orElseThrow();
        order.setStatus(OrderStatus.SHIPPED);
        orderRepository.save(order);
        outboxService.saveEvent(OrderEvents.ORDER_SHIPPED, buildPayload(orderId));
    }

    private void compensateAll(String orderId, List<String> completedSteps) {
        for (int i = completedSteps.size() - 1; i >= 0; i--) {
            String step = completedSteps.get(i);
            try {
                compensate(orderId, step);
            } catch (Exception e) {
                log.error("Compensation failed for step {} on order {}: {}", step, orderId, e.getMessage(), e);
            }
        }
    }

    private void compensate(String orderId, String step) {
        log.warn("Compensating step: {} for order: {}", step, orderId);
        Order order = orderRepository.findByOrderId(orderId).orElseThrow();
        switch (step) {
            case "ship" -> {
                order.setStatus(OrderStatus.PAID);
                orderRepository.save(order);
            }
            case "payment" -> {
                order.setStatus(OrderStatus.APPROVED);
                orderRepository.save(order);
                outboxService.saveEvent(OrderEvents.ORDER_COMPENSATE_PAYMENT, buildPayload(orderId));
            }
            case "approve" -> {
                order.setStatus(OrderStatus.CANCELLED);
                orderRepository.save(order);
                outboxService.saveEvent(OrderEvents.ORDER_COMPENSATE_APPROVAL, buildPayload(orderId));
            }
            default -> {
                order.setStatus(OrderStatus.FAILED);
                orderRepository.save(order);
            }
        }
    }

    private String buildPayload(String orderId) {
        try {
            return objectMapper.writeValueAsString(new EventPayload(orderId));
        } catch (JsonProcessingException e) {
            return String.format("{\"orderId\":\"%s\"}", orderId);
        }
    }

    public Optional<Order> getOrder(String orderId) {
        return orderRepository.findByOrderId(orderId);
    }

    record EventPayload(String orderId) {}
}
