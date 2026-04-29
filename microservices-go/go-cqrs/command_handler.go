package main

import (
	"errors"

	"github.com/gin-gonic/gin"
)

type CommandHandler struct {
	eventStore *EventStore
}

func NewCommandHandler(es *EventStore) *CommandHandler {
	return &CommandHandler{eventStore: es}
}

func (h *CommandHandler) Create(c *gin.Context) {
	var cmd CreateProductCommand
	if err := c.ShouldBindJSON(&cmd); err != nil {
		c.JSON(400, gin.H{"error": err.Error()})
		return
	}

	id := generateID()
	product := Product{
		ID:          id,
		Name:        cmd.Name,
		Price:       cmd.Price,
		Description: cmd.Description,
		CreatedAt:   timeNow(),
		UpdatedAt:   timeNow(),
	}

	event := Event{
		Aggregate: id,
		Type:      "ProductCreated",
		Payload:   ProductCreatedEvent{Product: product},
	}
	h.eventStore.Append(event)

	c.JSON(201, product)
}

func (h *CommandHandler) Update(c *gin.Context) {
	id := c.Param("id")

	var cmd UpdateProductCommand
	if err := c.ShouldBindJSON(&cmd); err != nil {
		c.JSON(400, gin.H{"error": err.Error()})
		return
	}

	events := h.eventStore.GetByAggregate(id)
	agg := RebuildAggregate(events)
	if agg == nil || agg.Deleted {
		c.JSON(404, gin.H{"error": "product not found"})
		return
	}

	name := agg.Name
	price := agg.Price
	if cmd.Name != nil {
		name = *cmd.Name
	}
	if cmd.Price != nil {
		price = *cmd.Price
	}

	product := Product{
		ID:        id,
		Name:      name,
		Price:     price,
		CreatedAt: agg.CreatedAt,
		UpdatedAt: timeNow(),
	}

	event := Event{
		Aggregate: id,
		Type:      "ProductUpdated",
		Payload:   ProductUpdatedEvent{Product: product, Timestamp: timeNow()},
	}
	h.eventStore.Append(event)

	c.JSON(200, product)
}

func (h *CommandHandler) Delete(c *gin.Context) {
	id := c.Param("id")

	events := h.eventStore.GetByAggregate(id)
	agg := RebuildAggregate(events)
	if agg == nil || agg.Deleted {
		c.JSON(404, gin.H{"error": "product not found"})
		return
	}

	event := Event{
		Aggregate: id,
		Type:      "ProductDeleted",
		Payload:   ProductDeletedEvent{ProductID: id, Timestamp: timeNow()},
	}
	h.eventStore.Append(event)

	c.JSON(200, gin.H{"message": "product deleted", "id": id})
}

var errNotFound = errors.New("not found")
