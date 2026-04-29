package com.example.cqrs.event;

public record ProductCreatedEvent(
    String productId,
    String name,
    String description,
    double price
) {}
