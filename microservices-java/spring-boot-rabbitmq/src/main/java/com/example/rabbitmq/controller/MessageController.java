package com.example.rabbitmq.controller;

import com.example.rabbitmq.model.Message;
import com.example.rabbitmq.producer.MessageProducer;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.time.Instant;
import java.util.Map;
import java.util.UUID;

@RestController
@RequestMapping("/messages")
@RequiredArgsConstructor
public class MessageController {
    private final MessageProducer producer;

    @PostMapping
    public ResponseEntity<Map<String, String>> sendMessage(@RequestBody Map<String, String> request) {
        String messageId = UUID.randomUUID().toString();
        Message message = new Message(
            messageId,
            "ORDER_CREATED",
            Instant.now(),
            request.getOrDefault("content", "default")
        );
        producer.send(message);
        return ResponseEntity.ok(Map.of("messageId", messageId, "status", "sent"));
    }
}
