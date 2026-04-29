package main

type Message struct {
	Content string `json:"content" binding:"required"`
}

type MessageEvent struct {
	Content   string `json:"content"`
	Timestamp int64  `json:"timestamp"`
	RoutingKey string `json:"routing_key"`
}
