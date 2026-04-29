package com.example.cqrs.command;

public record CreateProductCommand(
    String productId,
    String name,
    String description,
    double price
) {}
