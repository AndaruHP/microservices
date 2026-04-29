package com.example.cqrs;

import com.example.cqrs.aggregate.ProductAggregate;
import com.example.cqrs.command.CreateProductCommand;
import com.example.cqrs.command.DeleteProductCommand;
import com.example.cqrs.command.UpdateProductCommand;
import com.example.cqrs.event.ProductCreatedEvent;
import com.example.cqrs.event.ProductDeletedEvent;
import com.example.cqrs.event.ProductUpdatedEvent;
import org.axonframework.test.aggregate.AggregateTestFixture;
import org.axonframework.test.aggregate.FixtureConfiguration;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;

class ProductAggregateTest {

    private FixtureConfiguration<ProductAggregate> fixture;

    @BeforeEach
    void setUp() {
        fixture = new AggregateTestFixture<>(ProductAggregate.class);
    }

    @Test
    void testCreateProduct() {
        fixture.givenNoPriorActivity()
            .when(new CreateProductCommand("prod-1", "Laptop", "High-performance laptop", 999.99))
            .expectEvents(new ProductCreatedEvent("prod-1", "Laptop", "High-performance laptop", 999.99));
    }

    @Test
    void testUpdateProduct() {
        fixture.given(new ProductCreatedEvent("prod-1", "Laptop", "High-performance laptop", 999.99))
            .when(new UpdateProductCommand("prod-1", "Gaming Laptop", "Ultra gaming laptop", 1499.99))
            .expectEvents(new ProductUpdatedEvent("prod-1", "Gaming Laptop", "Ultra gaming laptop", 1499.99));
    }

    @Test
    void testDeleteProduct() {
        fixture.given(new ProductCreatedEvent("prod-1", "Laptop", "High-performance laptop", 999.99))
            .when(new DeleteProductCommand("prod-1"))
            .expectEvents(new ProductDeletedEvent("prod-1"));
    }

    @Test
    void testFullLifecycle() {
        fixture.givenNoPriorActivity()
            .when(new CreateProductCommand("prod-1", "Laptop", "High-performance laptop", 999.99))
            .expectEvents(new ProductCreatedEvent("prod-1", "Laptop", "High-performance laptop", 999.99));

        fixture.given(new ProductCreatedEvent("prod-1", "Laptop", "High-performance laptop", 999.99))
            .when(new UpdateProductCommand("prod-1", "Gaming Laptop", "Ultra gaming laptop", 1499.99))
            .expectEvents(new ProductUpdatedEvent("prod-1", "Gaming Laptop", "Ultra gaming laptop", 1499.99));

        fixture.given(
                new ProductCreatedEvent("prod-1", "Laptop", "High-performance laptop", 999.99),
                new ProductUpdatedEvent("prod-1", "Gaming Laptop", "Ultra gaming laptop", 1499.99))
            .when(new DeleteProductCommand("prod-1"))
            .expectEvents(new ProductDeletedEvent("prod-1"));
    }
}
