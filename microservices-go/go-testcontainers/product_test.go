package main

import (
	"context"
	"database/sql"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"github.com/gin-gonic/gin"
	"github.com/testcontainers/testcontainers-go"
	"github.com/testcontainers/testcontainers-go/modules/postgres"
	"github.com/testcontainers/testcontainers-go/wait"
)

func setupTestContainer(t *testing.T) (*sql.DB, func()) {
	ctx := context.Background()

	pgContainer, err := postgres.Run(ctx,
		"postgres:16-alpine",
		postgres.WithDatabase("testdb"),
		postgres.WithUsername("testuser"),
		postgres.WithPassword("testpass"),
		testcontainers.WithWaitStrategy(
			wait.ForLog("database system is ready to accept connections").
				WithOccurrence(2).WithStartupTimeout(30*time.Second),
		),
	)
	if err != nil {
		t.Fatalf("Failed to start postgres container: %v", err)
	}

	connStr, err := pgContainer.ConnectionString(ctx, "sslmode=disable")
	if err != nil {
		t.Fatalf("Failed to get connection string: %v", err)
	}

	db, err := sql.Open("postgres", connStr)
	if err != nil {
		t.Fatalf("Failed to open database: %v", err)
	}

	cleanup := func() {
		db.Close()
		pgContainer.Terminate(ctx)
	}

	return db, cleanup
}

func TestProductCRUD(t *testing.T) {
	db, cleanup := setupTestContainer(t)
	defer cleanup()

	repo := NewRepository(db)
	if err := repo.Init(context.Background()); err != nil {
		t.Fatalf("Failed to init repository: %v", err)
	}

	service := NewProductService(repo)
	handler := NewProductHandler(service)

	router := gin.New()
	router.POST("/products", handler.CreateProduct)
	router.GET("/products/:id", handler.GetProduct)
	router.PUT("/products/:id", handler.UpdateProduct)
	router.DELETE("/products/:id", handler.DeleteProduct)

	t.Run("Create Product", func(t *testing.T) {
		body := `{"name":"Test Product","description":"A test product","price":29.99,"quantity":100}`
		resp := httptest.NewRecorder()
		req, _ := http.NewRequest("POST", "/products", strings.NewReader(body))
		req.Header.Set("Content-Type", "application/json")
		router.ServeHTTP(resp, req)

		if resp.Code != http.StatusCreated {
			t.Errorf("Expected status 201, got %d. Body: %s", resp.Code, resp.Body.String())
		}
	})

	t.Run("Get Product", func(t *testing.T) {
		createBody := `{"name":"Another Product","description":"Another test","price":19.99,"quantity":50}`
		createResp := httptest.NewRecorder()
		createReq, _ := http.NewRequest("POST", "/products", strings.NewReader(createBody))
		createReq.Header.Set("Content-Type", "application/json")
		router.ServeHTTP(createResp, createReq)

		if createResp.Code != http.StatusCreated {
			t.Fatalf("Failed to create product: %s", createResp.Body.String())
		}

		resp := httptest.NewRecorder()
		req, _ := http.NewRequest("GET", "/products/1", nil)
		router.ServeHTTP(resp, req)

		if resp.Code != http.StatusOK {
			t.Errorf("Expected status 200, got %d", resp.Code)
		}
	})

	t.Run("Update Product", func(t *testing.T) {
		updateBody := `{"name":"Updated Product","description":"Updated desc","price":39.99,"quantity":200}`
		resp := httptest.NewRecorder()
		req, _ := http.NewRequest("PUT", "/products/1", strings.NewReader(updateBody))
		req.Header.Set("Content-Type", "application/json")
		router.ServeHTTP(resp, req)

		if resp.Code != http.StatusOK {
			t.Errorf("Expected status 200, got %d. Body: %s", resp.Code, resp.Body.String())
		}
	})

	t.Run("Delete Product", func(t *testing.T) {
		resp := httptest.NewRecorder()
		req, _ := http.NewRequest("DELETE", "/products/1", nil)
		router.ServeHTTP(resp, req)

		if resp.Code != http.StatusOK {
			t.Errorf("Expected status 200, got %d", resp.Code)
		}
	})
}

func TestProductValidation(t *testing.T) {
	db, cleanup := setupTestContainer(t)
	defer cleanup()

	repo := NewRepository(db)
	repo.Init(context.Background())

	service := NewProductService(repo)

	t.Run("Empty name should fail", func(t *testing.T) {
		product := &Product{Name: "", Price: 10.0, Quantity: 1}
		err := service.CreateProduct(context.Background(), product)
		if err == nil {
			t.Error("Expected error for empty name, got nil")
		}
	})

	t.Run("Negative price should fail", func(t *testing.T) {
		product := &Product{Name: "Test", Price: -1.0, Quantity: 1}
		err := service.CreateProduct(context.Background(), product)
		if err == nil {
			t.Error("Expected error for negative price, got nil")
		}
	})
}
