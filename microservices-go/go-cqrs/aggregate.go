package main

import (
	"fmt"
	"time"
)

type ProductAggregate struct {
	ID        string
	Name      string
	Price     float64
	Version   int
	Deleted   bool
	CreatedAt time.Time
	UpdatedAt time.Time
}

func NewProductAggregate(id, name string, price float64) *ProductAggregate {
	now := time.Now()
	return &ProductAggregate{
		ID:        id,
		Name:      name,
		Price:     price,
		Version:   1,
		CreatedAt: now,
		UpdatedAt: now,
	}
}

func (a *ProductAggregate) Update(name string, price float64) {
	a.Name = name
	a.Price = price
	a.Version++
	a.UpdatedAt = time.Now()
}

func (a *ProductAggregate) Delete() {
	a.Deleted = true
	a.Version++
	a.UpdatedAt = time.Now()
}

func (a *ProductAggregate) ToProduct() Product {
	return Product{
		ID:        a.ID,
		Name:      a.Name,
		Price:     a.Price,
		CreatedAt: a.CreatedAt,
		UpdatedAt: a.UpdatedAt,
	}
}

func RebuildAggregate(events []Event) *ProductAggregate {
	var agg *ProductAggregate
	for _, e := range events {
		switch e.Type {
		case "ProductCreated":
			if evt, ok := e.Payload.(ProductCreatedEvent); ok {
				agg = &ProductAggregate{
					ID:        evt.Product.ID,
					Name:      evt.Product.Name,
					Price:     evt.Product.Price,
					Version:   1,
					CreatedAt: evt.Product.CreatedAt,
					UpdatedAt: evt.Product.UpdatedAt,
				}
			}
		case "ProductUpdated":
			if agg != nil {
				if evt, ok := e.Payload.(ProductUpdatedEvent); ok {
					agg.Update(evt.Product.Name, evt.Product.Price)
				}
			}
		case "ProductDeleted":
			if agg != nil {
				agg.Delete()
			}
		}
	}
	return agg
}

func generateID() string {
	return fmt.Sprintf("prod-%d", time.Now().UnixNano())
}
