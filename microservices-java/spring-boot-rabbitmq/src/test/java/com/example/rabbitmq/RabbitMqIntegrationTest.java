package com.example.rabbitmq;

import com.example.rabbitmq.config.RabbitMqConfig;
import com.example.rabbitmq.consumer.MessageConsumer;
import com.example.rabbitmq.model.Message;
import com.example.rabbitmq.producer.MessageProducer;
import org.junit.jupiter.api.Test;
import org.springframework.amqp.rabbit.core.RabbitTemplate;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.test.context.DynamicPropertyRegistry;
import org.springframework.test.context.DynamicPropertySource;
import org.testcontainers.containers.RabbitMQContainer;
import org.testcontainers.junit.jupiter.Container;
import org.testcontainers.junit.jupiter.Testcontainers;

import java.time.Instant;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicReference;

import static org.awaitility.Awaitility.await;
import static org.junit.jupiter.api.Assertions.*;

@SpringBootTest
@Testcontainers
class RabbitMqIntegrationTest {

    @Container
    static RabbitMQContainer rabbitMQContainer = new RabbitMQContainer("rabbitmq:3.13-management");

    @DynamicPropertySource
    static void rabbitProperties(DynamicPropertyRegistry registry) {
        registry.add("spring.rabbitmq.host", rabbitMQContainer::getHost);
        registry.add("spring.rabbitmq.port", () -> String.valueOf(rabbitMQContainer.getAmqpPort()));
    }

    @Autowired
    private MessageProducer producer;

    @Autowired
    private RabbitTemplate rabbitTemplate;

    @Autowired
    private MessageConsumer consumer;

    @Test
    void shouldSendAndReceiveMessage() {
        Message message = new Message(
            "test-msg-1",
            "ORDER_CREATED",
            Instant.now(),
            "test order content"
        );

        AtomicReference<Message> received = consumer.getReceivedMessage();

        producer.send(message);

        await().atMost(10, TimeUnit.SECONDS).untilAsserted(() -> {
            assertNotNull(received.get());
            assertEquals("test-msg-1", received.get().messageId());
            assertEquals("ORDER_CREATED", received.get().type());
        });
    }

    @Test
    void contextLoads() {
        assertNotNull(producer);
        assertNotNull(rabbitTemplate);
    }
}
