package com.example.cqrs.query;

import com.example.cqrs.event.*;
import com.example.cqrs.model.ProductView;
import lombok.extern.slf4j.Slf4j;
import org.axonframework.eventhandling.EventHandler;
import org.axonframework.queryhandling.QueryHandler;
import org.springframework.stereotype.Component;

import java.util.List;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.stream.Collectors;

@Component
@Slf4j
public class ProductQueryHandler {

    private final Map<String, ProductView> productViews = new ConcurrentHashMap<>();

    @EventHandler
    public void on(ProductCreatedEvent event) {
        log.info("Handling ProductCreatedEvent: {}", event.productId());
        ProductView view = new ProductView(
            event.productId(),
            event.name(),
            event.description(),
            event.price()
        );
        productViews.put(event.productId(), view);
    }

    @EventHandler
    public void on(ProductUpdatedEvent event) {
        log.info("Handling ProductUpdatedEvent: {}", event.productId());
        ProductView view = productViews.get(event.productId());
        if (view != null) {
            view.setName(event.name());
            view.setDescription(event.description());
            view.setPrice(event.price());
        }
    }

    @EventHandler
    public void on(ProductDeletedEvent event) {
        log.info("Handling ProductDeletedEvent: {}", event.productId());
        productViews.remove(event.productId());
    }

    @QueryHandler
    public ProductView handle(GetProductQuery query) {
        return productViews.get(query.productId());
    }

    @QueryHandler
    public List<ProductView> handle(GetAllProductsQuery query) {
        return productViews.values().stream()
            .collect(Collectors.toList());
    }
}
