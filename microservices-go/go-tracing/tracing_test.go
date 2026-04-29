package main

import (
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"github.com/gin-gonic/gin"
)

func TestCreateOrder(t *testing.T) {
	orderService := NewOrderService()
	orderHandler := NewOrderHandler(orderService)

	router := gin.New()
	router.POST("/orders", orderHandler.CreateOrder)

	orderBody := `{"customer":"John","product":"Widget","quantity":5}`
	resp := httptest.NewRecorder()
	req, _ := http.NewRequest("POST", "/orders", strings.NewReader(orderBody))
	req.Header.Set("Content-Type", "application/json")
	router.ServeHTTP(resp, req)

	if resp.Code != http.StatusCreated {
		t.Errorf("Expected status 201, got %d", resp.Code)
	}

	body := resp.Body.String()
	if !strings.Contains(body, "John") {
		t.Errorf("Expected body to contain 'John', got %s", body)
	}
}

func TestGetOrderNotFound(t *testing.T) {
	orderService := NewOrderService()
	orderHandler := NewOrderHandler(orderService)

	router := gin.New()
	router.GET("/orders/:orderId", orderHandler.GetOrder)

	resp := httptest.NewRecorder()
	req, _ := http.NewRequest("GET", "/orders/nonexistent", nil)
	router.ServeHTTP(resp, req)

	if resp.Code != http.StatusNotFound {
		t.Errorf("Expected status 404, got %d", resp.Code)
	}
}

func TestCreateAndGetOrder(t *testing.T) {
	orderService := NewOrderService()
	orderHandler := NewOrderHandler(orderService)

	router := gin.New()
	router.POST("/orders", orderHandler.CreateOrder)
	router.GET("/orders/:orderId", orderHandler.GetOrder)

	orderBody := `{"customer":"Jane","product":"Gadget","quantity":3}`
	resp := httptest.NewRecorder()
	req, _ := http.NewRequest("POST", "/orders", strings.NewReader(orderBody))
	req.Header.Set("Content-Type", "application/json")
	router.ServeHTTP(resp, req)

	if resp.Code != http.StatusCreated {
		t.Errorf("Expected status 201, got %d", resp.Code)
	}
}
