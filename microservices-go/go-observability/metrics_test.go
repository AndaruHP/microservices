package main

import (
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"github.com/gin-gonic/gin"
)

func TestHealthEndpoint(t *testing.T) {
	router := setupTestRouter()
	resp := httptest.NewRecorder()
	req, _ := http.NewRequest("GET", "/actuator/health", nil)
	router.ServeHTTP(resp, req)

	if resp.Code != http.StatusOK {
		t.Errorf("Expected status 200, got %d", resp.Code)
	}

	body := resp.Body.String()
	if !strings.Contains(body, "UP") {
		t.Errorf("Expected body to contain 'UP', got %s", body)
	}
}

func TestPrometheusMetricsEndpoint(t *testing.T) {
	router := setupTestRouter()
	resp := httptest.NewRecorder()
	req, _ := http.NewRequest("GET", "/metrics", nil)
	router.ServeHTTP(resp, req)

	if resp.Code != http.StatusOK {
		t.Errorf("Expected status 200, got %d", resp.Code)
	}

	body := resp.Body.String()
	if !strings.Contains(body, "orders_created_total") {
		t.Errorf("Expected metrics to contain 'orders_created_total', got %s", body)
	}
}

func TestCreateAndRetrieveOrder(t *testing.T) {
	router := setupTestRouter()

	orderBody := `{"customer":"John","product":"Widget","quantity":5}`
	resp := httptest.NewRecorder()
	req, _ := http.NewRequest("POST", "/orders", strings.NewReader(orderBody))
	req.Header.Set("Content-Type", "application/json")
	router.ServeHTTP(resp, req)

	if resp.Code != http.StatusCreated {
		t.Errorf("Expected status 201, got %d", resp.Code)
	}

	resp = httptest.NewRecorder()
	req, _ = http.NewRequest("GET", "/orders/count", nil)
	router.ServeHTTP(resp, req)

	if resp.Code != http.StatusOK {
		t.Errorf("Expected status 200, got %d", resp.Code)
	}

	body := resp.Body.String()
	if !strings.Contains(body, `"count":1`) {
		t.Errorf("Expected count to be 1, got %s", body)
	}
}

func setupTestRouter() *gin.Engine {
	setupMetrics()
	orderService := NewOrderService()
	orderHandler := NewOrderHandler(orderService)

	router := gin.New()
	router.Use(prometheusMiddleware())
	router.POST("/orders", orderHandler.CreateOrder)
	router.GET("/orders/:orderId", orderHandler.GetOrder)
	router.GET("/orders/count", orderHandler.GetOrderCount)
	router.GET("/actuator/health", healthHandler)
	router.GET("/metrics", gin.WrapH(getPrometheusHandler()))

	return router
}
