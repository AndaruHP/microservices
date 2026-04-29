package com.example.cqrs.event;

public record ProductUpdatedEvent(
    String productId,
    String name,
    String description,
    double price
) {}
