package com.example.cqrs.command;

import lombok.RequiredArgsConstructor;
import org.axonframework.commandhandling.gateway.CommandGateway;
import org.springframework.stereotype.Service;

import java.util.concurrent.CompletableFuture;

@Service
@RequiredArgsConstructor
public class ProductCommandHandler {

    private final CommandGateway commandGateway;

    public CompletableFuture<String> createProduct(CreateProductCommand command) {
        return commandGateway.send(command);
    }

    public CompletableFuture<String> updateProduct(UpdateProductCommand command) {
        return commandGateway.send(command);
    }

    public CompletableFuture<String> deleteProduct(DeleteProductCommand command) {
        return commandGateway.send(command);
    }
}
