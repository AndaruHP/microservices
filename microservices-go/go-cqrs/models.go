package main

import "time"

type Product struct {
	ID          string    `json:"id"`
	Name        string    `json:"name"`
	Price       float64   `json:"price"`
	Description string    `json:"description"`
	CreatedAt   time.Time `json:"created_at"`
	UpdatedAt   time.Time `json:"updated_at"`
}

type CreateProductCommand struct {
	Name        string  `json:"name" binding:"required"`
	Price       float64 `json:"price" binding:"required,gt=0"`
	Description string  `json:"description"`
}

type UpdateProductCommand struct {
	Name        *string  `json:"name"`
	Price       *float64 `json:"price" binding:"gt=0"`
	Description *string  `json:"description"`
}

type ProductDeletedEvent struct {
	ProductID string
	Timestamp time.Time
}

type ProductCreatedEvent struct {
	Product Product
}

type ProductUpdatedEvent struct {
	Product   Product
	Timestamp time.Time
}
