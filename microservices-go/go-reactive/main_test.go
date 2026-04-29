package main

import (
	"testing"
	"time"
)

func TestUserModel(t *testing.T) {
	user := User{
		ID:        1,
		Name:      "Test User",
		Email:     "test@example.com",
		Age:       25,
		CreatedAt: time.Now(),
		UpdatedAt: time.Now(),
	}

	if user.ID != 1 {
		t.Errorf("expected ID 1, got %d", user.ID)
	}
	if user.Name != "Test User" {
		t.Errorf("expected name 'Test User', got %s", user.Name)
	}
}

func TestCreateUserRequest(t *testing.T) {
	req := CreateUserRequest{
		Name:  "John",
		Email: "john@example.com",
		Age:   30,
	}

	if req.Name == "" {
		t.Error("name should not be empty")
	}
	if req.Email == "" {
		t.Error("email should not be empty")
	}
	if req.Age <= 0 {
		t.Error("age should be positive")
	}
}

func TestUserSearchQuery(t *testing.T) {
	query := UserSearchQuery{
		Name:   "test",
		Limit:  10,
		Offset: 0,
	}

	if query.Name != "test" {
		t.Errorf("expected name 'test', got %s", query.Name)
	}
	if query.Limit != 10 {
		t.Errorf("expected limit 10, got %d", query.Limit)
	}
}

func TestBulkCreateRequest(t *testing.T) {
	req := BulkCreateRequest{
		Users: []CreateUserRequest{
			{Name: "User1", Email: "u1@test.com", Age: 20},
			{Name: "User2", Email: "u2@test.com", Age: 25},
		},
	}

	if len(req.Users) != 2 {
		t.Errorf("expected 2 users, got %d", len(req.Users))
	}
}

func TestStreamMessage(t *testing.T) {
	msg := StreamMessage{
		Type: "user",
		Data: User{ID: 1, Name: "Test"},
	}

	if msg.Type != "user" {
		t.Errorf("expected type 'user', got %s", msg.Type)
	}
}

func TestBulkCreateResponse(t *testing.T) {
	resp := &BulkCreateResponse{
		Created: []User{{ID: 1, Name: "User1"}},
		Errors:  []string{"error1"},
	}

	if len(resp.Created) != 1 {
		t.Errorf("expected 1 created, got %d", len(resp.Created))
	}
	if len(resp.Errors) != 1 {
		t.Errorf("expected 1 error, got %d", len(resp.Errors))
	}
}
