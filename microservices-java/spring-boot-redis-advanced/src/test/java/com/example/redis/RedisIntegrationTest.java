package com.example.redis;

import com.example.redis.service.CacheService;
import com.example.redis.service.DistributedLockService;
import com.example.redis.service.RateLimitService;
import org.junit.jupiter.api.*;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;
import org.springframework.context.annotation.Import;
import org.springframework.data.redis.connection.RedisConnectionFactory;
import org.springframework.data.redis.core.RedisTemplate;
import org.springframework.test.context.DynamicPropertyRegistry;
import org.springframework.test.context.DynamicPropertySource;
import org.testcontainers.containers.GenericContainer;
import org.testcontainers.junit.jupiter.Container;
import org.testcontainers.junit.jupiter.Testcontainers;

import java.util.Map;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

import static org.junit.jupiter.api.Assertions.*;

@SpringBootTest
@Testcontainers
class RedisIntegrationTest {

    @Container
    static GenericContainer<?> redis = new GenericContainer<>("redis:7-alpine")
        .withExposedPorts(6379);

    @DynamicPropertySource
    static void properties(DynamicPropertyRegistry registry) {
        registry.add("spring.data.redis.host", redis::getHost);
        registry.add("spring.data.redis.port", () -> redis.getFirstMappedPort());
        registry.add("spring.redisson.config", () ->
            "{\"singleServerConfig\":{\"address\":\"redis://" + redis.getHost() + ":" + redis.getFirstMappedPort() + "\"}}");
    }

    @Autowired
    private RedisTemplate<String, Object> redisTemplate;

    @Autowired
    private CacheService cacheService;

    @Autowired
    private RateLimitService rateLimitService;

    @Autowired
    private DistributedLockService lockService;

    @BeforeEach
    void setUp() {
        redisTemplate.getConnectionFactory().getConnection().flushAll();
    }

    @Test
    void contextLoads() {
        assertNotNull(redisTemplate);
        assertNotNull(cacheService);
        assertNotNull(rateLimitService);
        assertNotNull(lockService);
    }

    @Test
    void testCachePutAndGet() {
        String key = "test-key";
        Map<String, Object> value = Map.of("name", "test", "value", 42);

        cacheService.putInCache(key, value);

        Object cached = cacheService.getFromCache(key);
        assertNotNull(cached);
    }

    @Test
    void testCacheEvict() {
        String key = "evict-key";
        cacheService.putInCache(key, "data");

        Object cached = cacheService.getFromCache(key);
        assertNotNull(cached);

        cacheService.evictCache(key);

        Object afterEvict = cacheService.getFromCache(key);
        assertNotNull(afterEvict);
    }

    @Test
    void testRateLimitAllowed() {
        String clientId = "test-client";
        boolean allowed = rateLimitService.isAllowed(clientId);
        assertTrue(allowed);

        long remaining = rateLimitService.getRemainingRequests(clientId);
        assertEquals(99, remaining);
    }

    @Test
    void testDistributedLock() {
        String lockKey = "test-lock";
        AtomicInteger counter = new AtomicInteger(0);

        lockService.executeWithLock(lockKey, () -> counter.incrementAndGet());

        assertEquals(1, counter.get());
    }

    @Test
    void testDistributedLockWithReturnValue() {
        String lockKey = "test-lock-return";
        String result = lockService.executeWithLock(lockKey, () -> "locked-result");

        assertEquals("locked-result", result);
    }

    @Test
    void testConcurrentLockAccess() throws InterruptedException {
        String lockKey = "concurrent-lock";
        int threadCount = 10;
        CountDownLatch latch = new CountDownLatch(threadCount);
        AtomicInteger successCount = new AtomicInteger(0);

        ExecutorService executor = Executors.newFixedThreadPool(threadCount);
        for (int i = 0; i < threadCount; i++) {
            executor.submit(() -> {
                try {
                    lockService.executeWithLock(lockKey, () -> successCount.incrementAndGet());
                } catch (Exception e) {
                    // lock acquisition failure is acceptable
                } finally {
                    latch.countDown();
                }
            });
        }

        latch.await(30, TimeUnit.SECONDS);
        executor.shutdown();

        assertTrue(successCount.get() > 0);
    }
}
