package com.example.kafka;

import com.example.kafka.consumer.OrderEventConsumer;
import com.example.kafka.model.OrderEvent;
import com.example.kafka.producer.OrderEventProducer;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.kafka.test.context.EmbeddedKafka;
import org.springframework.test.context.TestPropertySource;

import java.time.Instant;
import java.util.concurrent.TimeUnit;

import static org.awaitility.Awaitility.await;
import static org.junit.jupiter.api.Assertions.*;

@SpringBootTest
@EmbeddedKafka(
    partitions = 1,
    topics = {"order-events"}
)
@TestPropertySource(properties = {
    "spring.kafka.consumer.auto-offset-reset=earliest"
})
class KafkaIntegrationTest {

    @Autowired
    private OrderEventProducer producer;

    @Autowired
    private OrderEventConsumer consumer;

    @Test
    void shouldProduceAndConsumeOrderEvent() {
        OrderEvent event = new OrderEvent(
            "test-order-123",
            "ORDER_CREATED",
            Instant.now(),
            "laptop"
        );

        producer.send(event);

        await()
            .atMost(10, TimeUnit.SECONDS)
            .untilAsserted(() ->
                assertTrue(consumer.hasReceived(event.orderId()))
            );
    }
}
