package com.example.rabbitmq.model;

import java.time.Instant;

public record Message(
    String messageId,
    String type,
    Instant timestamp,
    String content
) {}
