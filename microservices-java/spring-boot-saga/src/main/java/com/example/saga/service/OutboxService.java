package com.example.saga.service;

import com.example.saga.model.EventStatus;
import com.example.saga.model.OutboxEvent;
import com.example.saga.repository.OutboxRepository;
import com.example.saga.model.Order;
import com.example.saga.repository.OrderRepository;
import lombok.extern.slf4j.Slf4j;
import org.springframework.beans.factory.annotation.Value;
import org.springframework.kafka.core.KafkaTemplate;
import org.springframework.scheduling.annotation.Scheduled;
import org.springframework.stereotype.Service;
import org.springframework.transaction.annotation.Transactional;

import java.time.Instant;
import java.util.List;
import java.util.Optional;
import java.util.UUID;

@Service
@Slf4j
public class OutboxService {

    private final OutboxRepository outboxRepository;
    private final OrderRepository orderRepository;
    private final Optional<KafkaTemplate<String, Object>> kafkaTemplate;

    @Value("${saga.kafka.enabled:true}")
    private boolean kafkaEnabled;

    public OutboxService(OutboxRepository outboxRepository,
                         OrderRepository orderRepository,
                         Optional<KafkaTemplate<String, Object>> kafkaTemplate) {
        this.outboxRepository = outboxRepository;
        this.orderRepository = orderRepository;
        this.kafkaTemplate = kafkaTemplate;
    }

    @Transactional
    public void saveEvent(String eventType, String payload) {
        OutboxEvent event = new OutboxEvent();
        event.setEventId(UUID.randomUUID().toString());
        event.setEventType(eventType);
        event.setPayload(payload);
        event.setStatus(EventStatus.PENDING);
        event.setCreatedAt(Instant.now());
        outboxRepository.save(event);
        log.info("Outbox event saved: {}", event.getEventId());
    }

    @Transactional
    public void saveOrder(Order order) {
        orderRepository.save(order);
        log.info("Order saved: {}", order.getOrderId());
    }

    @Scheduled(fixedDelay = 1000)
    public void publishPendingEvents() {
        if (!kafkaEnabled || kafkaTemplate.isEmpty()) {
            return;
        }

        List<OutboxEvent> pending = outboxRepository.findByStatus(EventStatus.PENDING);
        for (OutboxEvent event : pending) {
            markAsProcessing(event);
            publishEvent(event);
        }

        List<OutboxEvent> failed = outboxRepository.findByStatus(EventStatus.FAILED);
        Instant retryThreshold = Instant.now().minusSeconds(60);
        for (OutboxEvent event : failed) {
            if (event.getRetryCount() < 3 && event.getCreatedAt().isBefore(retryThreshold)) {
                markAsProcessing(event);
                publishEvent(event);
            }
        }
    }

    @Transactional
    public void markAsProcessing(OutboxEvent event) {
        event.setStatus(EventStatus.PROCESSING);
        outboxRepository.save(event);
    }

    @Transactional
    public void publishEvent(OutboxEvent event) {
        try {
            kafkaTemplate.get().send(event.getEventType(), event.getPayload());
            event.setStatus(EventStatus.PUBLISHED);
            outboxRepository.save(event);
            log.info("Outbox event published: {}", event.getEventId());
        } catch (Exception e) {
            event.setStatus(EventStatus.FAILED);
            event.setRetryCount(event.getRetryCount() + 1);
            outboxRepository.save(event);
            log.error("Failed to publish outbox event: {} (attempt {}/3)", event.getEventId(), event.getRetryCount(), e);
        }
    }
}
