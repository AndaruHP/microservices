package com.example.kafka.model;

import java.time.Instant;

public record OrderEvent(
    String orderId,
    String type,
    Instant timestamp,
    String payload
) {}
