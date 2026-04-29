package com.example.resilience.controller;

import com.example.resilience.service.ExternalService;
import com.example.resilience.service.ResilientService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.Map;
import java.util.concurrent.ExecutionException;

@RestController
@RequestMapping("/resilience")
@RequiredArgsConstructor
public class ResilienceController {

    private final ResilientService resilientService;
    private final ExternalService externalService;

    @PostMapping("/circuit-breaker")
    public ResponseEntity<Map<String, String>> circuitBreaker(
            @RequestBody Map<String, String> request) {
        String result = resilientService.callWithCircuitBreaker(
            request.getOrDefault("input", "test"));
        return ResponseEntity.ok(Map.of("result", result));
    }

    @PostMapping("/bulkhead")
    public ResponseEntity<Map<String, String>> bulkhead(
            @RequestBody Map<String, String> request) {
        String result = resilientService.callWithBulkhead(
            request.getOrDefault("input", "test"));
        return ResponseEntity.ok(Map.of("result", result));
    }

    @PostMapping("/rate-limiter")
    public ResponseEntity<Map<String, String>> rateLimiter(
            @RequestBody Map<String, String> request) {
        String result = resilientService.callWithRateLimiter(
            request.getOrDefault("input", "test"));
        return ResponseEntity.ok(Map.of("result", result));
    }

    @PostMapping("/time-limiter")
    public ResponseEntity<Map<String, String>> timeLimiter(
            @RequestBody Map<String, String> request) throws ExecutionException, InterruptedException {
        String result = resilientService.callWithTimeLimiter(
            request.getOrDefault("input", "test")).get();
        return ResponseEntity.ok(Map.of("result", result));
    }

    @PostMapping("/external-service/fail")
    public ResponseEntity<Void> setExternalServiceFail() {
        externalService.setShouldFail(true);
        return ResponseEntity.ok().build();
    }

    @PostMapping("/external-service/recover")
    public ResponseEntity<Void> setExternalServiceRecover() {
        externalService.setShouldFail(false);
        return ResponseEntity.ok().build();
    }

    @GetMapping("/external-service/count")
    public ResponseEntity<Map<String, Integer>> getCallCount() {
        return ResponseEntity.ok(Map.of("callCount", externalService.getCallCount()));
    }
}
