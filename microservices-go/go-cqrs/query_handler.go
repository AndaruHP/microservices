package main

import (
	"time"

	"github.com/gin-gonic/gin"
)

type QueryHandler struct {
	eventStore *EventStore
}

func NewQueryHandler(es *EventStore) *QueryHandler {
	return &QueryHandler{eventStore: es}
}

func (h *QueryHandler) GetByID(c *gin.Context) {
	id := c.Param("id")

	events := h.eventStore.GetByAggregate(id)
	agg := RebuildAggregate(events)
	if agg == nil || agg.Deleted {
		c.JSON(404, gin.H{"error": "product not found"})
		return
	}

	c.JSON(200, agg.ToProduct())
}

func (h *QueryHandler) GetAll(c *gin.Context) {
	allEvents := h.eventStore.GetAll()

	aggregateIDs := make(map[string]bool)
	for _, e := range allEvents {
		aggregateIDs[e.Aggregate] = true
	}

	var products []Product
	for id := range aggregateIDs {
		events := h.eventStore.GetByAggregate(id)
		agg := RebuildAggregate(events)
		if agg != nil && !agg.Deleted {
			products = append(products, agg.ToProduct())
		}
	}

	c.JSON(200, products)
}

func (h *QueryHandler) GetHistory(c *gin.Context) {
	id := c.Param("id")
	events := h.eventStore.GetByAggregate(id)

	c.JSON(200, gin.H{
		"product_id": id,
		"events":     events,
		"count":      len(events),
	})
}

func timeNow() time.Time {
	return time.Now()
}
