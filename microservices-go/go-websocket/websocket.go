package main

import (
	"encoding/json"
	"log/slog"
	"net/http"
	"sync"
	"time"

	"github.com/gorilla/websocket"
)

type WebSocketConn struct {
	Conn   *websocket.Conn
	mu     sync.Mutex
}

var upgrader = websocket.Upgrader{
	CheckOrigin: func(r *http.Request) bool {
		return true
	},
}

func (ws *WebSocketConn) WriteJSON(v interface{}) error {
	ws.mu.Lock()
	defer ws.mu.Unlock()
	return ws.Conn.WriteJSON(v)
}

func (ws *WebSocketConn) ReadMessage() (int, []byte, error) {
	return ws.Conn.ReadMessage()
}

func (ws *WebSocketConn) Close() error {
	return ws.Conn.Close()
}

func (c *Client) ReadPump() {
	defer func() {
		c.Room.Broadcast <- &BroadcastMessage{
			Type:       "leave",
			SenderID:   c.UserID,
			SenderName: c.Username,
			Timestamp:  time.Now().UnixMilli(),
		}
		c.Room.RemoveClient(c)
		c.Connection.Close()
	}()

	for {
		_, message, err := c.Connection.ReadMessage()
		if err != nil {
			if websocket.IsUnexpectedCloseError(err, websocket.CloseGoingAway, websocket.CloseAbnormalClosure) {
				slog.Error("websocket error", "error", err)
			}
			break
		}

		var wsMsg WSMessage
		if err := json.Unmarshal(message, &wsMsg); err != nil {
			slog.Error("failed to unmarshal message", "error", err)
			continue
		}

		wsMsg.SenderID = c.UserID
		wsMsg.SenderName = c.Username
		wsMsg.Timestamp = time.Now().UnixMilli()

		c.Room.Broadcast <- &BroadcastMessage{
			Type:       wsMsg.Type,
			Content:    wsMsg.Content,
			SenderID:   wsMsg.SenderID,
			SenderName: wsMsg.SenderName,
			Timestamp:  wsMsg.Timestamp,
		}
	}
}

func (c *Client) WritePump() {
	for {
		writer, err := c.Connection.Conn.NextWriter(websocket.TextMessage)
		if err != nil {
			slog.Error("write pump error", "error", err)
			return
		}
		if err := writer.Close(); err != nil {
			slog.Error("writer close error", "error", err)
			return
		}
	}
}
