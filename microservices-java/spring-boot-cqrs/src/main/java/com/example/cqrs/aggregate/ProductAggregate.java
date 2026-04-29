package com.example.cqrs.aggregate;

import com.example.cqrs.command.*;
import com.example.cqrs.event.*;
import lombok.NoArgsConstructor;
import org.axonframework.commandhandling.CommandHandler;
import org.axonframework.eventsourcing.EventSourcingHandler;
import org.axonframework.modelling.command.AggregateIdentifier;
import org.axonframework.modelling.command.AggregateLifecycle;
import org.axonframework.spring.stereotype.Aggregate;

@Aggregate
@NoArgsConstructor
public class ProductAggregate {

    @AggregateIdentifier
    private String productId;
    private String name;
    private String description;
    private double price;
    private boolean deleted;

    @CommandHandler
    public ProductAggregate(CreateProductCommand command) {
        AggregateLifecycle.apply(new ProductCreatedEvent(
            command.productId(),
            command.name(),
            command.description(),
            command.price()
        ));
    }

    @CommandHandler
    public void handle(UpdateProductCommand command) {
        if (deleted) throw new IllegalStateException("Product is deleted");
        AggregateLifecycle.apply(new ProductUpdatedEvent(
            command.productId(),
            command.name(),
            command.description(),
            command.price()
        ));
    }

    @CommandHandler
    public void handle(DeleteProductCommand command) {
        if (deleted) throw new IllegalStateException("Product is deleted");
        AggregateLifecycle.apply(new ProductDeletedEvent(command.productId()));
    }

    @EventSourcingHandler
    public void on(ProductCreatedEvent event) {
        this.productId = event.productId();
        this.name = event.name();
        this.description = event.description();
        this.price = event.price();
    }

    @EventSourcingHandler
    public void on(ProductUpdatedEvent event) {
        this.name = event.name();
        this.description = event.description();
        this.price = event.price();
    }

    @EventSourcingHandler
    public void on(ProductDeletedEvent event) {
        this.deleted = true;
        AggregateLifecycle.markDeleted();
    }
}
