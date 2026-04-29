package main

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.com/gin-gonic/gin"
)

func TestRESTCreateOrder(t *testing.T) {
	gin.SetMode(gin.TestMode)
	store := NewOrderStore()
	r := gin.New()
	handler := NewOrderRESTHandler(store)
	handler.RegisterRoutes(r)

	t.Run("valid order", func(t *testing.T) {
		body := `{"customer":"alice","item":"laptop","quantity":1,"price":999.99}`
		req, _ := http.NewRequest("POST", "/api/orders", bytes.NewBufferString(body))
		req.Header.Set("Content-Type", "application/json")
		w := httptest.NewRecorder()
		r.ServeHTTP(w, req)

		if w.Code != 201 {
			t.Errorf("expected 201, got %d", w.Code)
		}

		var resp map[string]interface{}
		json.Unmarshal(w.Body.Bytes(), &resp)
		if resp["customer"] != "alice" {
			t.Errorf("expected customer=alice, got %v", resp["customer"])
		}
	})

	t.Run("invalid order", func(t *testing.T) {
		body := `{"wrong":"field"}`
		req, _ := http.NewRequest("POST", "/api/orders", bytes.NewBufferString(body))
		req.Header.Set("Content-Type", "application/json")
		w := httptest.NewRecorder()
		r.ServeHTTP(w, req)

		if w.Code != 400 {
			t.Errorf("expected 400, got %d", w.Code)
		}
	})
}

func TestOrderStore(t *testing.T) {
	store := NewOrderStore()

	store.Add(Order{ID: "1", Customer: "alice", Item: "laptop", Quantity: 1, Price: 999.99})
	store.Add(Order{ID: "2", Customer: "bob", Item: "mouse", Quantity: 2, Price: 49.99})
	store.Add(Order{ID: "3", Customer: "alice", Item: "keyboard", Quantity: 1, Price: 149.99})

	t.Run("get orders by customer", func(t *testing.T) {
		orders := store.GetByCustomer("alice")
		if len(orders) != 2 {
			t.Errorf("expected 2 orders for alice, got %d", len(orders))
		}
	})

	t.Run("get orders for non-existent customer", func(t *testing.T) {
		orders := store.GetByCustomer("charlie")
		if len(orders) != 0 {
			t.Errorf("expected 0 orders for charlie, got %d", len(orders))
		}
	})
}

func TestGetOrdersEndpoint(t *testing.T) {
	gin.SetMode(gin.TestMode)
	store := NewOrderStore()
	store.Add(Order{ID: "1", Customer: "alice", Item: "laptop", Quantity: 1, Price: 999.99})

	r := gin.New()
	handler := NewOrderRESTHandler(store)
	handler.RegisterRoutes(r)

	req, _ := http.NewRequest("GET", "/api/orders/alice", nil)
	w := httptest.NewRecorder()
	r.ServeHTTP(w, req)

	if w.Code != 200 {
		t.Errorf("expected 200, got %d", w.Code)
	}

	var resp map[string]interface{}
	json.Unmarshal(w.Body.Bytes(), &resp)
	if resp["count"].(float64) != 1 {
		t.Errorf("expected count=1, got %v", resp["count"])
	}
}
