package com.example.cqrs.model;

import lombok.Data;

@Data
public class ProductView {
    private String productId;
    private String name;
    private String description;
    private double price;

    public ProductView() {}

    public ProductView(String productId, String name, String description, double price) {
        this.productId = productId;
        this.name = name;
        this.description = description;
        this.price = price;
    }
}
