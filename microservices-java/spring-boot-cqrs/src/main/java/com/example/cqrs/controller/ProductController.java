package com.example.cqrs.controller;

import com.example.cqrs.command.*;
import com.example.cqrs.model.ProductView;
import com.example.cqrs.query.*;
import lombok.RequiredArgsConstructor;
import org.axonframework.messaging.responsetypes.ResponseTypes;
import org.axonframework.queryhandling.QueryGateway;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;
import java.util.Map;
import java.util.concurrent.CompletableFuture;

@RestController
@RequestMapping("/products")
@RequiredArgsConstructor
public class ProductController {

    private final ProductCommandHandler commandHandler;
    private final QueryGateway queryGateway;

    @PostMapping
    public CompletableFuture<ResponseEntity<Map<String, String>>> createProduct(
            @RequestBody Map<String, Object> request) {
        String productId = (String) request.get("productId");
        String name = (String) request.get("name");
        if (productId == null || productId.isBlank()) throw new IllegalArgumentException("productId is required");
        if (name == null || name.isBlank()) throw new IllegalArgumentException("name is required");
        Object priceObj = request.get("price");
        if (priceObj == null) throw new IllegalArgumentException("price is required");
        double price = Double.parseDouble(priceObj.toString());
        if (price < 0) throw new IllegalArgumentException("price must be non-negative");
        CreateProductCommand command = new CreateProductCommand(
            productId,
            name,
            (String) request.get("description"),
            price
        );
        return commandHandler.createProduct(command)
            .thenApply(id -> ResponseEntity.ok(Map.of("productId", id, "status", "created")));
    }

    @PutMapping("/{productId}")
    public CompletableFuture<ResponseEntity<Map<String, String>>> updateProduct(
            @PathVariable String productId,
            @RequestBody Map<String, Object> request) {
        String name = (String) request.get("name");
        if (name == null || name.isBlank()) throw new IllegalArgumentException("name is required");
        Object priceObj = request.get("price");
        if (priceObj == null) throw new IllegalArgumentException("price is required");
        double price = Double.parseDouble(priceObj.toString());
        if (price < 0) throw new IllegalArgumentException("price must be non-negative");
        UpdateProductCommand command = new UpdateProductCommand(
            productId,
            name,
            (String) request.get("description"),
            price
        );
        return commandHandler.updateProduct(command)
            .thenApply(id -> ResponseEntity.ok(Map.of("productId", id, "status", "updated")));
    }

    @DeleteMapping("/{productId}")
    public CompletableFuture<ResponseEntity<Map<String, String>>> deleteProduct(
            @PathVariable String productId) {
        if (productId == null || productId.isBlank()) throw new IllegalArgumentException("productId is required");
        DeleteProductCommand command = new DeleteProductCommand(productId);
        return commandHandler.deleteProduct(command)
            .thenApply(id -> ResponseEntity.ok(Map.of("productId", id, "status", "deleted")));
    }

    @GetMapping("/{productId}")
    public CompletableFuture<ResponseEntity<ProductView>> getProduct(@PathVariable String productId) {
        return queryGateway.query(new GetProductQuery(productId), ProductView.class)
            .thenApply(ResponseEntity::ok)
            .exceptionally(e -> ResponseEntity.notFound().build());
    }

    @GetMapping
    public CompletableFuture<ResponseEntity<List<ProductView>>> getAllProducts() {
        return queryGateway.query(new GetAllProductsQuery(), ResponseTypes.multipleInstancesOf(ProductView.class))
            .thenApply(ResponseEntity::ok)
            .exceptionally(e -> ResponseEntity.ok(List.of()));
    }
}
