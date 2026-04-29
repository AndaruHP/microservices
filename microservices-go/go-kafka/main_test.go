package main

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.com/gin-gonic/gin"
)

func TestOrderBinding(t *testing.T) {
	gin.SetMode(gin.TestMode)
	r := gin.New()

	r.POST("/orders", func(c *gin.Context) {
		var order Order
		if err := c.ShouldBindJSON(&order); err != nil {
			c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}
		c.JSON(http.StatusOK, gin.H{"item": order.Item})
	})

	t.Run("valid order", func(t *testing.T) {
		body := `{"item":"laptop"}`
		req, _ := http.NewRequest("POST", "/orders", bytes.NewBufferString(body))
		req.Header.Set("Content-Type", "application/json")
		w := httptest.NewRecorder()
		r.ServeHTTP(w, req)

		if w.Code != http.StatusOK {
			t.Errorf("expected 200, got %d", w.Code)
		}

		var resp map[string]string
		json.Unmarshal(w.Body.Bytes(), &resp)
		if resp["item"] != "laptop" {
			t.Errorf("expected item=laptop, got %s", resp["item"])
		}
	})

	t.Run("invalid order", func(t *testing.T) {
		body := `{"wrong":"field"}`
		req, _ := http.NewRequest("POST", "/orders", bytes.NewBufferString(body))
		req.Header.Set("Content-Type", "application/json")
		w := httptest.NewRecorder()
		r.ServeHTTP(w, req)

		if w.Code != http.StatusBadRequest {
			t.Errorf("expected 400, got %d", w.Code)
		}
	})
}

func TestOrderEventSerialization(t *testing.T) {
	event := OrderEvent{
		Item:      "laptop",
		Timestamp: 1234567890,
	}

	data, err := json.Marshal(event)
	if err != nil {
		t.Fatalf("failed to marshal: %v", err)
	}

	var decoded OrderEvent
	if err := json.Unmarshal(data, &decoded); err != nil {
		t.Fatalf("failed to unmarshal: %v", err)
	}

	if decoded.Item != event.Item {
		t.Errorf("expected item=%s, got %s", event.Item, decoded.Item)
	}
	if decoded.Timestamp != event.Timestamp {
		t.Errorf("expected timestamp=%d, got %d", event.Timestamp, decoded.Timestamp)
	}
}
