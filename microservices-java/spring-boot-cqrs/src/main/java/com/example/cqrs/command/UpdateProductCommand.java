package com.example.cqrs.command;

import org.axonframework.modelling.command.TargetAggregateIdentifier;

public record UpdateProductCommand(
    @TargetAggregateIdentifier
    String productId,
    String name,
    String description,
    double price
) {}
