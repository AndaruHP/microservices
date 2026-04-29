package com.example.websocket.model;

public record ChatMessage(
    String roomId,
    String sender,
    String content,
    Type type
) {
    public enum Type {
        JOIN, MESSAGE, LEAVE
    }
}
