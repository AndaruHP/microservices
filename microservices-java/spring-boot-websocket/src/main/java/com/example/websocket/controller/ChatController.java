package com.example.websocket.controller;

import com.example.websocket.model.ChatMessage;
import lombok.extern.slf4j.Slf4j;
import org.springframework.messaging.handler.annotation.DestinationVariable;
import org.springframework.messaging.handler.annotation.MessageMapping;
import org.springframework.messaging.handler.annotation.Payload;
import org.springframework.messaging.simp.SimpMessagingTemplate;
import org.springframework.stereotype.Controller;

@Controller
@Slf4j
public class ChatController {

    private final SimpMessagingTemplate messagingTemplate;

    public ChatController(SimpMessagingTemplate messagingTemplate) {
        this.messagingTemplate = messagingTemplate;
    }

    @MessageMapping("/chat/{roomId}")
    public void handleChat(@DestinationVariable String roomId, @Payload ChatMessage message) {
        validateRoomId(roomId);
        validateMessage(message);
        log.info("Chat message in room {}: sender={}, content={}", roomId, message.sender(), message.content());
        messagingTemplate.convertAndSend(
            "/topic/room/" + roomId,
            new ChatMessage(roomId, message.sender(), message.content(), ChatMessage.Type.MESSAGE)
        );
    }

    private void validateRoomId(String roomId) {
        if (roomId == null || roomId.isBlank()) {
            throw new IllegalArgumentException("Room ID must not be null or empty");
        }
        if (roomId.contains("../")) {
            throw new IllegalArgumentException("Room ID contains invalid path sequence");
        }
    }

    private void validateMessage(ChatMessage message) {
        if (message == null) {
            throw new IllegalArgumentException("Message must not be null");
        }
        if (message.sender() == null || message.sender().isBlank()) {
            throw new IllegalArgumentException("Sender must not be null or empty");
        }
        if (message.sender().contains("<") || message.sender().contains(">")) {
            throw new IllegalArgumentException("Sender contains invalid characters");
        }
        if (message.content() == null || message.content().isBlank()) {
            throw new IllegalArgumentException("Content must not be null or empty");
        }
    }

    @MessageMapping("/chat/{roomId}/join")
    public void handleJoin(@DestinationVariable String roomId, @Payload ChatMessage message) {
        log.info("User {} joined room {}", message.sender(), roomId);
        messagingTemplate.convertAndSend(
            "/topic/room/" + roomId,
            new ChatMessage(roomId, "SYSTEM", message.sender() + " joined the room", ChatMessage.Type.JOIN)
        );
    }

    @MessageMapping("/chat/{roomId}/leave")
    public void handleLeave(@DestinationVariable String roomId, @Payload ChatMessage message) {
        log.info("User {} left room {}", message.sender(), roomId);
        messagingTemplate.convertAndSend(
            "/topic/room/" + roomId,
            new ChatMessage(roomId, "SYSTEM", message.sender() + " left the room", ChatMessage.Type.LEAVE)
        );
    }
}
