package com.example.websocket.controller;

import lombok.extern.slf4j.Slf4j;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.Set;
import java.util.concurrent.ConcurrentHashMap;

@RestController
@RequestMapping("/rooms")
@Slf4j
public class RoomController {

    private final Set<String> rooms = ConcurrentHashMap.newKeySet();

    @GetMapping
    public ResponseEntity<Set<String>> getRooms() {
        return ResponseEntity.ok(rooms);
    }

    @PostMapping
    public ResponseEntity<String> createRoom(@RequestBody String roomName) {
        validateRoomName(roomName);
        rooms.add(roomName);
        log.info("Room created: {}", roomName);
        return ResponseEntity.ok(roomName);
    }

    @DeleteMapping("/{roomName}")
    public ResponseEntity<Void> deleteRoom(@PathVariable String roomName) {
        validateRoomName(roomName);
        rooms.remove(roomName);
        log.info("Room deleted: {}", roomName);
        return ResponseEntity.noContent().build();
    }

    private void validateRoomName(String roomName) {
        if (roomName == null || roomName.isBlank()) {
            throw new IllegalArgumentException("Room name must not be null or empty");
        }
        if (roomName.contains("../")) {
            throw new IllegalArgumentException("Room name contains invalid path sequence");
        }
    }
}
