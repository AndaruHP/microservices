package main

import (
	"bytes"
	"encoding/json"
	"fmt"
	"io"
	"log/slog"
	"net/http"
	"time"

	"go-multi-service/shared"

	"github.com/gin-gonic/gin"
)

type Gateway struct {
	orderURL     string
	inventoryURL string
	client       *http.Client
}

func NewGateway(orderURL, inventoryURL string) *Gateway {
	return &Gateway{
		orderURL:     orderURL,
		inventoryURL: inventoryURL,
		client: &http.Client{
			Timeout: 10 * time.Second,
		},
	}
}

func (g *Gateway) CreateOrder(c *gin.Context) {
	var order shared.Order
	if err := c.ShouldBindJSON(&order); err != nil {
		c.JSON(http.StatusBadRequest, shared.NewAPIResponse(nil, err.Error()))
		return
	}

	productURL := fmt.Sprintf("%s/products/%s", g.inventoryURL, order.ProductID)
	resp, err := g.client.Get(productURL)
	if err != nil {
		c.JSON(http.StatusBadGateway, shared.NewAPIResponse(nil, "inventory service unavailable"))
		return
	}
	defer resp.Body.Close()

	var productResp shared.APIResponse
	body, _ := io.ReadAll(resp.Body)
	if err := json.Unmarshal(body, &productResp); err != nil {
		c.JSON(http.StatusBadGateway, shared.NewAPIResponse(nil, "failed to parse inventory response"))
		return
	}

	productData, ok := productResp.Data.(map[string]interface{})
	if !ok {
		c.JSON(http.StatusBadGateway, shared.NewAPIResponse(nil, "invalid product data"))
		return
	}

	price, _ := productData["price"].(float64)
	quantity, _ := productData["quantity"].(float64)
	order.Total = price * float64(order.Quantity)

	if int(quantity) < order.Quantity {
		c.JSON(http.StatusBadRequest, shared.NewAPIResponse(nil, "insufficient inventory"))
		return
	}

	orderData, _ := json.Marshal(order)
	orderResp, err := g.client.Post(g.orderURL+"/orders", "application/json", bytes.NewReader(orderData))
	if err != nil {
		c.JSON(http.StatusBadGateway, shared.NewAPIResponse(nil, "order service unavailable"))
		return
	}
	defer orderResp.Body.Close()

	orderBody, _ := io.ReadAll(orderResp.Body)
	var orderResponse shared.APIResponse
	json.Unmarshal(orderBody, &orderResponse)

	c.JSON(orderResp.StatusCode, orderResponse)
}

func (g *Gateway) GetOrder(c *gin.Context) {
	id := c.Param("id")
	url := fmt.Sprintf("%s/orders/%s", g.orderURL, id)

	resp, err := g.client.Get(url)
	if err != nil {
		c.JSON(http.StatusBadGateway, shared.NewAPIResponse(nil, "order service unavailable"))
		return
	}
	defer resp.Body.Close()

	body, _ := io.ReadAll(resp.Body)
	var orderResponse shared.APIResponse
	json.Unmarshal(body, &orderResponse)

	c.JSON(resp.StatusCode, orderResponse)
}

func (g *Gateway) HealthCheck(c *gin.Context) {
	healthy := true
	services := map[string]string{
		"order-service":     g.orderURL + "/health",
		"inventory-service": g.inventoryURL + "/health",
	}

	status := gin.H{"status": "UP", "service": "gateway"}

	for name, url := range services {
		resp, err := g.client.Get(url)
		if err != nil || resp.StatusCode != http.StatusOK {
			healthy = false
			status[name] = "DOWN"
		} else {
			status[name] = "UP"
			resp.Body.Close()
		}
	}

	if !healthy {
		status["status"] = "DEGRADED"
	}

	c.JSON(http.StatusOK, status)
}

func main() {
	gateway := NewGateway("http://localhost:8094", "http://localhost:8095")

	router := gin.Default()

	router.POST("/orders", gateway.CreateOrder)
	router.GET("/orders/:id", gateway.GetOrder)
	router.GET("/health", gateway.HealthCheck)

	slog.Info("Starting gateway", "port", 8096)
	if err := router.Run(":8096"); err != nil {
		slog.Error("Failed to start gateway", "error", err)
	}
}
