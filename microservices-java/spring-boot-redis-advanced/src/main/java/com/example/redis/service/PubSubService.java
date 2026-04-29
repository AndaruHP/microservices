package com.example.redis.service;

import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.data.redis.core.RedisTemplate;
import org.springframework.stereotype.Service;

@Service
@RequiredArgsConstructor
@Slf4j
public class PubSubService {

    private final RedisTemplate<String, Object> redisTemplate;
    private static final String CHANNEL = "notifications";

    public void publish(String message) {
        log.info("Publishing message to {}: {}", CHANNEL, message);
        redisTemplate.convertAndSend(CHANNEL, message);
    }
}
