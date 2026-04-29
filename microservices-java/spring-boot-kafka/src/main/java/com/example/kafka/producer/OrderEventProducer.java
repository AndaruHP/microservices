package com.example.kafka.producer;

import com.example.kafka.model.OrderEvent;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.kafka.core.KafkaTemplate;
import org.springframework.kafka.support.SendResult;
import org.springframework.stereotype.Service;

import java.util.concurrent.CompletableFuture;

@Service
@RequiredArgsConstructor
@Slf4j
public class OrderEventProducer {
    private final KafkaTemplate<String, OrderEvent> kafkaTemplate;
    private static final String TOPIC = "order-events";

    public CompletableFuture<SendResult<String, OrderEvent>> send(OrderEvent event) {
        log.info("Sending event: {}", event);
        CompletableFuture<SendResult<String, OrderEvent>> future = kafkaTemplate.send(TOPIC, event.orderId(), event);
        future.whenComplete((result, ex) -> {
            if (ex != null) {
                log.error("Failed to send event: orderId={}, error={}", event.orderId(), ex.getMessage(), ex);
            } else {
                log.info("Event sent successfully: orderId={}, partition={}, offset={}",
                        event.orderId(),
                        result.getRecordMetadata().partition(),
                        result.getRecordMetadata().offset());
            }
        });
        return future;
    }
}
