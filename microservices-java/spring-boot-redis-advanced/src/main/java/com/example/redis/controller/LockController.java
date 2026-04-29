package com.example.redis.controller;

import com.example.redis.service.DistributedLockService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.Map;
import java.util.UUID;

@RestController
@RequestMapping("/locks")
@RequiredArgsConstructor
public class LockController {

    private final DistributedLockService lockService;

    @PostMapping("/acquire/{lockKey}")
    public ResponseEntity<Map<String, String>> acquireLock(@PathVariable String lockKey) {
        try {
            String result = lockService.executeWithLock(lockKey, () -> "processed-" + UUID.randomUUID());
            return ResponseEntity.ok(Map.of("status", "locked", "result", result));
        } catch (Exception e) {
            return ResponseEntity.internalServerError()
                .body(Map.of("error", e.getMessage()));
        }
    }

    @PostMapping("/execute/{lockKey}")
    public ResponseEntity<Map<String, String>> executeWithLock(
            @PathVariable String lockKey,
            @RequestBody Map<String, String> request) {
        try {
            String result = lockService.executeWithLock(lockKey, () ->
                "executed-" + request.getOrDefault("action", "default"));
            return ResponseEntity.ok(Map.of("status", "executed", "result", result));
        } catch (Exception e) {
            return ResponseEntity.internalServerError()
                .body(Map.of("error", e.getMessage()));
        }
    }
}
