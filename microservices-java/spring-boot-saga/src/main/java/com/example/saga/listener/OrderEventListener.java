package com.example.saga.listener;

import lombok.extern.slf4j.Slf4j;
import org.springframework.boot.autoconfigure.condition.ConditionalOnProperty;
import org.springframework.kafka.annotation.KafkaListener;
import org.springframework.stereotype.Service;

@Service
@Slf4j
@ConditionalOnProperty(name = "saga.kafka.enabled", havingValue = "true", matchIfMissing = true)
public class OrderEventListener {

    @KafkaListener(topics = "order.created", groupId = "saga-group")
    public void onOrderCreated(String message) {
        log.info("Received order.created: {}", message);
    }

    @KafkaListener(topics = "order.approved", groupId = "saga-group")
    public void onOrderApproved(String message) {
        log.info("Received order.approved: {}", message);
    }

    @KafkaListener(topics = "order.paid", groupId = "saga-group")
    public void onOrderPaid(String message) {
        log.info("Received order.paid: {}", message);
    }

    @KafkaListener(topics = "order.shipped", groupId = "saga-group")
    public void onOrderShipped(String message) {
        log.info("Received order.shipped: {}", message);
    }

    @KafkaListener(topics = "order.cancelled", groupId = "saga-group")
    public void onOrderCancelled(String message) {
        log.info("Received order.cancelled: {}", message);
    }

    @KafkaListener(topics = "order.failed", groupId = "saga-group")
    public void onOrderFailed(String message) {
        log.info("Received order.failed: {}", message);
    }

    @KafkaListener(topics = "order.compensate.payment", groupId = "saga-group")
    public void onCompensatePayment(String message) {
        log.warn("Received compensation: order.compensate.payment: {}", message);
    }

    @KafkaListener(topics = "order.compensate.approval", groupId = "saga-group")
    public void onCompensateApproval(String message) {
        log.warn("Received compensation: order.compensate.approval: {}", message);
    }
}
