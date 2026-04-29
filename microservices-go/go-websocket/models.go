package main

import (
	"sync"
	"time"
)

type Room struct {
	mu        sync.RWMutex
	Name      string              `json:"name"`
	Members   map[string]*Client  `json:"-"`
	Broadcast chan *BroadcastMessage `json:"-"`
	CreatedAt time.Time           `json:"created_at"`
}

type Client struct {
	Connection *WebSocketConn
	Room       *Room
	UserID     string `json:"user_id"`
	Username   string `json:"username"`
}

type BroadcastMessage struct {
	Type      string `json:"type"`
	Content   string `json:"content"`
	SenderID  string `json:"sender_id"`
	SenderName string `json:"sender_name"`
	Timestamp int64  `json:"timestamp"`
}

type WSMessage struct {
	Type      string `json:"type"`
	Content   string `json:"content"`
	SenderID  string `json:"sender_id"`
	SenderName string `json:"sender_name"`
	Timestamp int64  `json:"timestamp"`
}

type JoinRequest struct {
	RoomName string `json:"room_name" binding:"required"`
	UserID   string `json:"user_id" binding:"required"`
	Username string `json:"username" binding:"required"`
}

type CreateRoomRequest struct {
	Name string `json:"name" binding:"required"`
}
