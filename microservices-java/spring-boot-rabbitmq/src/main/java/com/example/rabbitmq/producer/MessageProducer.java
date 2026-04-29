package com.example.rabbitmq.producer;

import com.example.rabbitmq.config.RabbitMqConfig;
import com.example.rabbitmq.model.Message;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.amqp.rabbit.core.RabbitTemplate;
import org.springframework.stereotype.Service;

@Service
@RequiredArgsConstructor
@Slf4j
public class MessageProducer {
    private final RabbitTemplate rabbitTemplate;

    public void send(Message message) {
        log.info("Sending message: {}", message);
        rabbitTemplate.convertAndSend(RabbitMqConfig.ORDER_EXCHANGE, RabbitMqConfig.ORDER_ROUTING_KEY, message, msg -> {
            msg.getMessageProperties().setDeliveryMode(org.springframework.amqp.core.MessageProperties.DEFAULT_DELIVERY_MODE);
            msg.getMessageProperties().setMessageId(message.messageId());
            return msg;
        });
    }
}
