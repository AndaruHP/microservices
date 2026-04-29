package com.example.redis.controller;

import com.example.redis.service.CacheService;
import com.example.redis.service.PubSubService;
import com.example.redis.service.RateLimitService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.HttpHeaders;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.Map;

@RestController
@RequestMapping("/data")
@RequiredArgsConstructor
public class DataController {

    private final CacheService cacheService;
    private final PubSubService pubSubService;
    private final RateLimitService rateLimitService;

    @GetMapping("/{key}")
    public ResponseEntity<?> getData(
            @PathVariable String key,
            @RequestHeader(value = "X-Client-Id", defaultValue = "default") String clientId) {
        if (!rateLimitService.isAllowed(clientId)) {
            return ResponseEntity.status(429)
                .header(HttpHeaders.RETRY_AFTER, "60")
                .header("Rate-Limit-Remaining", "0")
                .body(Map.of("error", "Rate limit exceeded", "remaining", 0));
        }

        Object data = cacheService.getFromCache(key);
        long remaining = rateLimitService.getRemainingRequests(clientId);
        return ResponseEntity.ok()
            .header("Rate-Limit-Remaining", String.valueOf(remaining))
            .body(data);
    }

    @PostMapping("/{key}")
    public ResponseEntity<?> putData(
            @PathVariable String key,
            @RequestBody Map<String, Object> value,
            @RequestHeader(value = "X-Client-Id", defaultValue = "default") String clientId) {
        if (!rateLimitService.isAllowed(clientId)) {
            return ResponseEntity.status(429)
                .header(HttpHeaders.RETRY_AFTER, "60")
                .header("Rate-Limit-Remaining", "0")
                .body(Map.of("error", "Rate limit exceeded", "remaining", 0));
        }

        cacheService.putInCache(key, value);
        long remaining = rateLimitService.getRemainingRequests(clientId);
        return ResponseEntity.ok()
            .header("Rate-Limit-Remaining", String.valueOf(remaining))
            .body(Map.of("status", "cached", "key", key));
    }

    @DeleteMapping("/{key}")
    public ResponseEntity<?> deleteData(@PathVariable String key) {
        cacheService.evictCache(key);
        return ResponseEntity.ok(Map.of("status", "evicted", "key", key));
    }

    @PostMapping("/notify")
    public ResponseEntity<?> notify(@RequestBody Map<String, String> request) {
        pubSubService.publish(request.getOrDefault("message", ""));
        return ResponseEntity.ok(Map.of("status", "published"));
    }

    @GetMapping("/rate-limit/{clientId}")
    public ResponseEntity<?> getRateLimit(@PathVariable String clientId) {
        return ResponseEntity.ok(Map.of(
            "clientId", clientId,
            "remaining", rateLimitService.getRemainingRequests(clientId)
        ));
    }
}
