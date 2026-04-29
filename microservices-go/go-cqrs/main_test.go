package main

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.com/gin-gonic/gin"
)

func setupTestServer() (*gin.Engine, *EventStore) {
	gin.SetMode(gin.TestMode)
	es := NewEventStore()
	r := gin.New()
	cmdH := NewCommandHandler(es)
	queryH := NewQueryHandler(es)

	api := r.Group("/products")
	{
		api.POST("", cmdH.Create)
		api.PUT("/:id", cmdH.Update)
		api.DELETE("/:id", cmdH.Delete)
		api.GET("/:id", queryH.GetByID)
		api.GET("", queryH.GetAll)
	}
	return r, es
}

func TestCreateProduct(t *testing.T) {
	r, _ := setupTestServer()
	body := `{"name":"Test","price":9.99}`
	req, _ := http.NewRequest("POST", "/products", bytes.NewReader([]byte(body)))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()
	r.ServeHTTP(w, req)

	if w.Code != 201 {
		t.Errorf("expected 201, got %d", w.Code)
	}
}

func TestGetAllProducts(t *testing.T) {
	r, _ := setupTestServer()
	body := `{"name":"Test","price":9.99}`
	req, _ := http.NewRequest("POST", "/products", bytes.NewReader([]byte(body)))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()
	r.ServeHTTP(w, req)

	req2, _ := http.NewRequest("GET", "/products", nil)
	w2 := httptest.NewRecorder()
	r.ServeHTTP(w2, req2)

	if w2.Code != 200 {
		t.Errorf("expected 200, got %d", w2.Code)
	}
}

func TestUpdateProduct(t *testing.T) {
	r, _ := setupTestServer()

	body := `{"name":"Original","price":10.0}`
	req, _ := http.NewRequest("POST", "/products", bytes.NewReader([]byte(body)))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()
	r.ServeHTTP(w, req)

	var created Product
	json.Unmarshal(w.Body.Bytes(), &created)

	updateBody := `{"name":"Updated","price":20.0}`
	req2, _ := http.NewRequest("PUT", "/products/"+created.ID, bytes.NewReader([]byte(updateBody)))
	req2.Header.Set("Content-Type", "application/json")
	w2 := httptest.NewRecorder()
	r.ServeHTTP(w2, req2)

	if w2.Code != 200 {
		t.Errorf("expected 200, got %d", w2.Code)
	}
}

func TestDeleteProduct(t *testing.T) {
	r, _ := setupTestServer()

	body := `{"name":"ToDelete","price":5.0}`
	req, _ := http.NewRequest("POST", "/products", bytes.NewReader([]byte(body)))
	req.Header.Set("Content-Type", "application/json")
	w := httptest.NewRecorder()
	r.ServeHTTP(w, req)

	var created Product
	json.Unmarshal(w.Body.Bytes(), &created)

	req2, _ := http.NewRequest("DELETE", "/products/"+created.ID, nil)
	w2 := httptest.NewRecorder()
	r.ServeHTTP(w2, req2)

	if w2.Code != 200 {
		t.Errorf("expected 200, got %d", w2.Code)
	}

	req3, _ := http.NewRequest("GET", "/products/"+created.ID, nil)
	w3 := httptest.NewRecorder()
	r.ServeHTTP(w3, req3)

	if w3.Code != 404 {
		t.Errorf("expected 404 after delete, got %d", w3.Code)
	}
}

func TestEventStoreConcurrency(t *testing.T) {
	es := NewEventStore()
	done := make(chan bool, 10)

	for i := 0; i < 10; i++ {
		go func(n int) {
			es.Append(Event{
				Aggregate: "agg-1",
				Type:      "TestEvent",
				Payload:   map[string]int{"n": n},
			})
			done <- true
		}(i)
	}

	for i := 0; i < 10; i++ {
		<-done
	}

	events := es.GetByAggregate("agg-1")
	if len(events) != 10 {
		t.Errorf("expected 10 events, got %d", len(events))
	}
}
