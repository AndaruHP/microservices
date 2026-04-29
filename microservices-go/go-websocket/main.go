package main

import (
	"log/slog"
	"net/http"
	"os"
	"os/signal"
	"syscall"

	"github.com/gin-gonic/gin"
)

func main() {
	roomManager := NewRoomManager()

	r := gin.Default()

	r.POST("/rooms", func(c *gin.Context) {
		var req CreateRoomRequest
		if err := c.ShouldBindJSON(&req); err != nil {
			c.JSON(http.StatusBadRequest, gin.H{"error": err.Error()})
			return
		}

		room := roomManager.CreateRoom(req.Name)
		c.JSON(http.StatusCreated, gin.H{
			"message":    "room created",
			"room_name":  room.Name,
			"members":    room.MemberCount(),
		})
	})

	r.GET("/rooms", func(c *gin.Context) {
		rooms := roomManager.ListRooms()
		type RoomInfo struct {
			Name    string `json:"name"`
			Members int    `json:"members"`
		}
		infos := make([]RoomInfo, 0, len(rooms))
		for _, room := range rooms {
			infos = append(infos, RoomInfo{
				Name:    room.Name,
				Members: room.MemberCount(),
			})
		}
		c.JSON(http.StatusOK, gin.H{"rooms": infos})
	})

	r.DELETE("/rooms/:name", func(c *gin.Context) {
		name := c.Param("name")
		if roomManager.DeleteRoom(name) {
			c.JSON(http.StatusOK, gin.H{"message": "room deleted", "room_name": name})
		} else {
			c.JSON(http.StatusNotFound, gin.H{"error": "room not found or cannot be deleted"})
		}
	})

	r.GET("/ws", func(c *gin.Context) {
		roomName := c.Query("room")
		if roomName == "" {
			roomName = "general"
		}

		userID := c.Query("user_id")
		username := c.Query("username")
		if userID == "" || username == "" {
			c.JSON(http.StatusBadRequest, gin.H{"error": "user_id and username are required"})
			return
		}

		room := roomManager.GetRoom(roomName)
		if room == nil {
			room = roomManager.CreateRoom(roomName)
		}

		conn, err := upgrader.Upgrade(c.Writer, c.Request, nil)
		if err != nil {
			slog.Error("websocket upgrade failed", "error", err)
			return
		}

		wsConn := &WebSocketConn{Conn: conn}
		client := &Client{
			Connection: wsConn,
			UserID:     userID,
			Username:   username,
		}

		room.AddClient(client)
		client.Room = room

		go client.WritePump()
		go client.ReadPump()
	})

	srv := &http.Server{
		Addr:    ":8082",
		Handler: r,
	}

	go func() {
		slog.Info("server starting on :8082")
		if err := srv.ListenAndServe(); err != nil && err != http.ErrServerClosed {
			slog.Error("server error", "error", err)
			os.Exit(1)
		}
	}()

	quit := make(chan os.Signal, 1)
	signal.Notify(quit, syscall.SIGINT, syscall.SIGTERM)
	<-quit

	slog.Info("shutting down...")
}
