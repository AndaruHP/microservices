package main

import (
	"bytes"
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.com/gin-gonic/gin"
)

func TestRoomManager(t *testing.T) {
	rm := NewRoomManager()

	t.Run("default room exists", func(t *testing.T) {
		room := rm.GetRoom("general")
		if room == nil {
			t.Fatal("expected general room to exist")
		}
	})

	t.Run("create room", func(t *testing.T) {
		room := rm.CreateRoom("test-room")
		if room == nil {
			t.Fatal("expected room to be created")
		}
		if room.Name != "test-room" {
			t.Errorf("expected name=test-room, got %s", room.Name)
		}
	})

	t.Run("delete room", func(t *testing.T) {
		rm.CreateRoom("to-delete")
		if !rm.DeleteRoom("to-delete") {
			t.Error("expected delete to succeed")
		}
		if rm.GetRoom("to-delete") != nil {
			t.Error("expected room to be deleted")
		}
	})

	t.Run("cannot delete general", func(t *testing.T) {
		if rm.DeleteRoom("general") {
			t.Error("expected general room deletion to fail")
		}
	})

	t.Run("list rooms", func(t *testing.T) {
		rooms := rm.ListRooms()
		if len(rooms) < 1 {
			t.Error("expected at least one room")
		}
	})
}

func TestRoomBinding(t *testing.T) {
	gin.SetMode(gin.TestMode)
	r := gin.New()
	rm := NewRoomManager()

	r.POST("/rooms", func(c *gin.Context) {
		var req CreateRoomRequest
		if err := c.ShouldBindJSON(&req); err != nil {
			c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}
		room := rm.CreateRoom(req.Name)
		c.JSON(http.StatusCreated, gin.H{"room_name": room.Name})
	})

	t.Run("valid room", func(t *testing.T) {
		body := `{"name":"engineering"}`
		req, _ := http.NewRequest("POST", "/rooms", bytes.NewBufferString(body))
		req.Header.Set("Content-Type", "application/json")
		w := httptest.NewRecorder()
		r.ServeHTTP(w, req)

		if w.Code != http.StatusCreated {
			t.Errorf("expected 201, got %d", w.Code)
		}
	})

	t.Run("invalid room", func(t *testing.T) {
		body := `{"wrong":"field"}`
		req, _ := http.NewRequest("POST", "/rooms", bytes.NewBufferString(body))
		req.Header.Set("Content-Type", "application/json")
		w := httptest.NewRecorder()
		r.ServeHTTP(w, req)

		if w.Code != http.StatusBadRequest {
			t.Errorf("expected 400, got %d", w.Code)
		}
	})
}

func TestBroadcastMessageSerialization(t *testing.T) {
	msg := BroadcastMessage{
		Type:       "message",
		Content:    "hello",
		SenderID:   "user1",
		SenderName: "Alice",
		Timestamp:  1234567890,
	}

	data, err := json.Marshal(msg)
	if err != nil {
		t.Fatalf("failed to marshal: %v", err)
	}

	var decoded BroadcastMessage
	if err := json.Unmarshal(data, &decoded); err != nil {
		t.Fatalf("failed to unmarshal: %v", err)
	}

	if decoded.Content != msg.Content {
		t.Errorf("expected content=%s, got %s", msg.Content, decoded.Content)
	}
}
