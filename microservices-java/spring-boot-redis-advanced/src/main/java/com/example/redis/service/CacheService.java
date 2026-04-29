package com.example.redis.service;

import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.cache.annotation.CacheEvict;
import org.springframework.cache.annotation.CachePut;
import org.springframework.cache.annotation.Cacheable;
import org.springframework.stereotype.Service;

import java.util.Map;

@Service
@RequiredArgsConstructor
@Slf4j
public class CacheService {

    @Cacheable(value = "data", key = "#key")
    public Object getFromCache(String key) {
        log.info("Cache miss, loading data for key: {}", key);
        return loadData(key);
    }

    @CachePut(value = "data", key = "#key")
    public Object putInCache(String key, Object value) {
        return value;
    }

    @CacheEvict(value = "data", key = "#key")
    public void evictCache(String key) {
        log.info("Cache evicted for key: {}", key);
    }

    private Object loadData(String key) {
        return Map.of("key", key, "value", "data-" + key, "timestamp", System.currentTimeMillis());
    }
}
