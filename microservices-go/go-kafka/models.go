package main

type Order struct {
	Item string `json:"item" binding:"required"`
}

type OrderEvent struct {
	Item    string `json:"item"`
	Timestamp int64 `json:"timestamp"`
}
