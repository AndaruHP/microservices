package main

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.com/gin-gonic/gin"
)

func TestMessageBinding(t *testing.T) {
	gin.SetMode(gin.TestMode)
	r := gin.New()

	r.POST("/messages", func(c *gin.Context) {
		var msg Message
		if err := c.ShouldBindJSON(&msg); err != nil {
			c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}
		c.JSON(http.StatusOK, gin.H{"content": msg.Content})
	})

	t.Run("valid message", func(t *testing.T) {
		body := `{"content":"test order"}`
		req, _ := http.NewRequest("POST", "/messages", bytes.NewBufferString(body))
		req.Header.Set("Content-Type", "application/json")
		w := httptest.NewRecorder()
		r.ServeHTTP(w, req)

		if w.Code != http.StatusOK {
			t.Errorf("expected 200, got %d", w.Code)
		}

		var resp map[string]string
		json.Unmarshal(w.Body.Bytes(), &resp)
		if resp["content"] != "test order" {
			t.Errorf("expected content=test order, got %s", resp["content"])
		}
	})

	t.Run("invalid message", func(t *testing.T) {
		body := `{"wrong":"field"}`
		req, _ := http.NewRequest("POST", "/messages", bytes.NewBufferString(body))
		req.Header.Set("Content-Type", "application/json")
		w := httptest.NewRecorder()
		r.ServeHTTP(w, req)

		if w.Code != http.StatusBadRequest {
			t.Errorf("expected 400, got %d", w.Code)
		}
	})
}

func TestMessageEventSerialization(t *testing.T) {
	event := MessageEvent{
		Content:    "test",
		Timestamp:  1234567890,
		RoutingKey: "order.created",
	}

	data, err := json.Marshal(event)
	if err != nil {
		t.Fatalf("failed to marshal: %v", err)
	}

	var decoded MessageEvent
	if err := json.Unmarshal(data, &decoded); err != nil {
		t.Fatalf("failed to unmarshal: %v", err)
	}

	if decoded.Content != event.Content {
		t.Errorf("expected content=%s, got %s", event.Content, decoded.Content)
	}
}
