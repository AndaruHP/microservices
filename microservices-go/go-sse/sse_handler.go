package main

import (
	"fmt"
	"log/slog"
	"net/http"

	"github.com/gin-gonic/gin"
)

type SSEHandler struct {
	service *EventService
}

func NewSSEHandler(service *EventService) *SSEHandler {
	return &SSEHandler{service: service}
}

func (h *SSEHandler) StreamEvents(c *gin.Context) {
	ch := h.service.Subscribe()
	c.Writer.Header().Set("Content-Type", "text/event-stream")
	c.Writer.Header().Set("Cache-Control", "no-cache")
	c.Writer.Header().Set("Connection", "keep-alive")
	c.Writer.Flush()

	for {
		select {
		case event, ok := <-ch:
			if !ok {
				return
			}
			fmt.Fprintf(c.Writer, "id: %s\n", event.ID)
			fmt.Fprintf(c.Writer, "event: %s\n", event.Type)
			fmt.Fprintf(c.Writer, "data: %s\n\n", event.Message)
			c.Writer.Flush()
		case <-c.Request.Context().Done():
			slog.Info("SSE client disconnected", "remote", c.Request.RemoteAddr)
			return
		}
	}
}

func (h *SSEHandler) StreamEventsFiltered(c *gin.Context) {
	eventType := c.Param("type")
	ch := h.service.SubscribeFiltered(eventType)

	c.Writer.Header().Set("Content-Type", "text/event-stream")
	c.Writer.Header().Set("Cache-Control", "no-cache")
	c.Writer.Header().Set("Connection", "keep-alive")
	c.Writer.Flush()

	for {
		select {
		case event, ok := <-ch:
			if !ok {
				return
			}
			fmt.Fprintf(c.Writer, "id: %s\n", event.ID)
			fmt.Fprintf(c.Writer, "event: %s\n", event.Type)
			fmt.Fprintf(c.Writer, "data: %s\n\n", event.Message)
			c.Writer.Flush()
		case <-c.Request.Context().Done():
			slog.Info("SSE client disconnected", "remote", c.Request.RemoteAddr)
			return
		}
	}
}

func (h *SSEHandler) GetEvents(c *gin.Context) {
	events := h.service.GetAll()
	c.JSON(http.StatusOK, gin.H{
		"events": events,
		"count":  len(events),
	})
}

func (h *SSEHandler) GetEventCount(c *gin.Context) {
	count := h.service.Count()
	c.JSON(http.StatusOK, gin.H{
		"count": count,
	})
}
