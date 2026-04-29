package main

import (
	"log/slog"
	"sync"
	"time"
)

type RoomManager struct {
	rooms map[string]*Room
	mu    sync.RWMutex
}

func NewRoomManager() *RoomManager {
	rm := &RoomManager{
		rooms: make(map[string]*Room),
	}
	rm.ensureDefaultRoom()
	return rm
}

func (rm *RoomManager) ensureDefaultRoom() {
	rm.mu.Lock()
	defer rm.mu.Unlock()
	if _, exists := rm.rooms["general"]; !exists {
		rm.rooms["general"] = &Room{
			Name:      "general",
			Members:   make(map[string]*Client),
			Broadcast: make(chan *BroadcastMessage, 256),
			CreatedAt: time.Now(),
		}
	}
}

func (rm *RoomManager) CreateRoom(name string) *Room {
	rm.mu.Lock()
	defer rm.mu.Unlock()

	if room, exists := rm.rooms[name]; exists {
		return room
	}

	room := &Room{
		Name:      name,
		Members:   make(map[string]*Client),
		Broadcast: make(chan *BroadcastMessage, 256),
		CreatedAt: time.Now(),
	}
	rm.rooms[name] = room

	go rm.broadcastLoop(room)

	slog.Info("room created", "name", name)
	return room
}

func (rm *RoomManager) GetRoom(name string) *Room {
	rm.mu.RLock()
	defer rm.mu.RUnlock()
	return rm.rooms[name]
}

func (rm *RoomManager) DeleteRoom(name string) bool {
	rm.mu.Lock()
	defer rm.mu.Unlock()

	room, exists := rm.rooms[name]
	if !exists {
		return false
	}

	if name == "general" {
		return false
	}

	for _, client := range room.Members {
		client.Connection.Close()
	}

	delete(rm.rooms, name)
	slog.Info("room deleted", "name", name)
	return true
}

func (rm *RoomManager) ListRooms() []*Room {
	rm.mu.RLock()
	defer rm.mu.RUnlock()

	rooms := make([]*Room, 0, len(rm.rooms))
	for _, room := range rm.rooms {
		rooms = append(rooms, room)
	}
	return rooms
}

func (rm *RoomManager) broadcastLoop(room *Room) {
	for msg := range room.Broadcast {
		room.mu.Lock()
		for _, client := range room.Members {
			err := client.Connection.WriteJSON(msg)
			if err != nil {
				slog.Error("failed to send message", "error", err, "user", client.UserID)
				client.Connection.Close()
				delete(room.Members, client.UserID)
			}
		}
		room.mu.Unlock()
	}
}

func (r *Room) AddClient(client *Client) {
	r.mu.Lock()
	defer r.mu.Unlock()
	r.Members[client.UserID] = client

	r.Broadcast <- &BroadcastMessage{
		Type:       "join",
		SenderID:   client.UserID,
		SenderName: client.Username,
		Timestamp:  time.Now().UnixMilli(),
	}
}

func (r *Room) RemoveClient(client *Client) {
	r.mu.Lock()
	defer r.mu.Unlock()
	delete(r.Members, client.UserID)
}

func (r *Room) MemberCount() int {
	r.mu.RLock()
	defer r.mu.RUnlock()
	return len(r.Members)
}
