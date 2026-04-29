package com.example.redis.service;

import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.data.redis.core.RedisTemplate;
import org.springframework.data.redis.core.script.DefaultRedisScript;
import org.springframework.stereotype.Service;

import java.time.Duration;
import java.util.Collections;
import java.util.List;

@Service
@RequiredArgsConstructor
@Slf4j
public class RateLimitService {

    private final RedisTemplate<String, Object> redisTemplate;
    private static final String RATE_LIMIT_KEY_PREFIX = "rate_limit:";
    private static final int MAX_REQUESTS = 100;
    private static final Duration WINDOW = Duration.ofMinutes(1);

    private static final String RATE_LIMIT_LUA_SCRIPT =
        "local key = KEYS[1]\n" +
        "local max = tonumber(ARGV[1])\n" +
        "local window = tonumber(ARGV[2])\n" +
        "local current = redis.call('GET', key)\n" +
        "if current == false then\n" +
        "  redis.call('SET', key, 1, 'EX', window)\n" +
        "  return max - 1\n" +
        "end\n" +
        "local count = tonumber(current)\n" +
        "if count >= max then\n" +
        "  return -1\n" +
        "end\n" +
        "redis.call('INCR', key)\n" +
        "return max - count - 1\n";

    public boolean isAllowed(String clientId) {
        String key = RATE_LIMIT_KEY_PREFIX + clientId;
        List<String> keys = Collections.singletonList(key);
        Long remaining = redisTemplate.execute(
            new DefaultRedisScript<>(RATE_LIMIT_LUA_SCRIPT, Long.class),
            keys,
            MAX_REQUESTS,
            WINDOW.getSeconds()
        );

        if (remaining == null || remaining < 0) {
            log.warn("Rate limit exceeded for client: {}", clientId);
            return false;
        }
        return true;
    }

    public long getRemainingRequests(String clientId) {
        String key = RATE_LIMIT_KEY_PREFIX + clientId;
        Object count = redisTemplate.opsForValue().get(key);
        long currentCount = count != null ? Long.parseLong(count.toString()) : 0;
        return Math.max(0, MAX_REQUESTS - currentCount);
    }
}
