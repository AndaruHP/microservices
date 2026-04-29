package com.example.rabbitmq.consumer;

import com.example.rabbitmq.model.Message;
import lombok.extern.slf4j.Slf4j;
import org.springframework.amqp.rabbit.annotation.RabbitListener;
import org.springframework.messaging.handler.annotation.Payload;
import org.springframework.stereotype.Service;

import java.util.concurrent.atomic.AtomicReference;

@Service
@Slf4j
public class MessageConsumer {

    private final AtomicReference<Message> receivedMessage = new AtomicReference<>();

    @RabbitListener(queues = "order-queue")
    public void consume(@Payload Message message) {
        log.info("Received message: messageId={}, type={}", message.messageId(), message.type());
        receivedMessage.set(message);
    }

    public AtomicReference<Message> getReceivedMessage() {
        return receivedMessage;
    }
}
