package com.example.inventory.model;

import com.example.shared.model.BaseEntity;
import jakarta.persistence.*;
import jakarta.validation.constraints.Min;
import jakarta.validation.constraints.NotBlank;

@Entity
@Table(name = "inventory")
public class Inventory extends BaseEntity {
    @NotBlank
    @Column(nullable = false, unique = true)
    private String item;

    @Min(0)
    @Column(nullable = false)
    private int quantity;

    @Column(nullable = false)
    private boolean available;

    public String getItem() {
        return item;
    }

    public void setItem(String item) {
        this.item = item;
    }

    public int getQuantity() {
        return quantity;
    }

    public void setQuantity(int quantity) {
        this.quantity = quantity;
    }

    public boolean isAvailable() {
        return available;
    }

    public void setAvailable(boolean available) {
        this.available = available;
    }
}
