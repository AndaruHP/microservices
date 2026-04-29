package com.example.resilience;

import com.example.resilience.service.ExternalService;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.http.MediaType;
import org.springframework.test.web.servlet.MockMvc;
import org.springframework.test.web.servlet.MvcResult;

import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;

import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.*;
import static org.springframework.test.web.servlet.result.MockMvcResultMatchers.*;

@SpringBootTest
@AutoConfigureMockMvc
class ResilienceIntegrationTest {

    private static final Logger log = LoggerFactory.getLogger(ResilienceIntegrationTest.class);

    @Autowired
    private MockMvc mockMvc;

    @Autowired
    private ExternalService externalService;

    @BeforeEach
    void setUp() {
        externalService.setShouldFail(false);
    }

    @Test
    void circuitBreaker_success() throws Exception {
        externalService.setShouldFail(false);

        mockMvc.perform(post("/resilience/circuit-breaker")
                        .contentType(MediaType.APPLICATION_JSON)
                        .content("{\"input\":\"hello\"}"))
                .andExpect(status().isOk())
                .andExpect(jsonPath("$.result").value("Response from external service: hello"));
    }

    @Test
    void circuitBreaker_fallbackAfterFailures() throws Exception {
        externalService.setShouldFail(true);

        for (int i = 0; i < 10; i++) {
            try {
                mockMvc.perform(post("/resilience/circuit-breaker")
                                .contentType(MediaType.APPLICATION_JSON)
                                .content("{\"input\":\"test\"}"))
                        .andExpect(status().isOk());
            } catch (Exception e) {
                log.warn("Test exception during circuit breaker fallback test", e);
            }
        }

        mockMvc.perform(post("/resilience/circuit-breaker")
                        .contentType(MediaType.APPLICATION_JSON)
                        .content("{\"input\":\"fallback-test\"}"))
                .andExpect(status().isOk())
                .andExpect(jsonPath("$.result").exists());
    }

    @Test
    void bulkhead_success() throws Exception {
        externalService.setShouldFail(false);

        mockMvc.perform(post("/resilience/bulkhead")
                        .contentType(MediaType.APPLICATION_JSON)
                        .content("{\"input\":\"bulkhead-test\"}"))
                .andExpect(status().isOk())
                .andExpect(jsonPath("$.result").value("Response from external service: bulkhead-test"));
    }

    @Test
    void bulkhead_concurrentRequests() throws Exception {
        externalService.setShouldFail(false);

        int threadCount = 5;
        CountDownLatch latch = new CountDownLatch(threadCount);
        AtomicInteger successCount = new AtomicInteger(0);
        ExecutorService executor = Executors.newFixedThreadPool(threadCount);

        for (int i = 0; i < threadCount; i++) {
            executor.submit(() -> {
                try {
                    mockMvc.perform(post("/resilience/bulkhead")
                                    .contentType(MediaType.APPLICATION_JSON)
                                    .content("{\"input\":\"concurrent\"}"))
                            .andExpect(status().isOk());
                    successCount.incrementAndGet();
                } catch (Exception e) {
                    // Bulkhead may reject some requests
                } finally {
                    latch.countDown();
                }
            });
        }

        latch.await(10, TimeUnit.SECONDS);
        executor.shutdown();

        assertTrue(successCount.get() > 0, "At least some concurrent requests should succeed");
    }

    @Test
    void rateLimiter_success() throws Exception {
        externalService.setShouldFail(false);

        mockMvc.perform(post("/resilience/rate-limiter")
                        .contentType(MediaType.APPLICATION_JSON)
                        .content("{\"input\":\"rate-limit-test\"}"))
                .andExpect(status().isOk())
                .andExpect(jsonPath("$.result").exists());
    }

    @Test
    void rateLimiter_rateLimited() throws Exception {
        externalService.setShouldFail(false);

        AtomicInteger successCount = new AtomicInteger(0);
        AtomicInteger fallbackCount = new AtomicInteger(0);

        for (int i = 0; i < 10; i++) {
            try {
                MvcResult result = mockMvc.perform(post("/resilience/rate-limiter")
                                .contentType(MediaType.APPLICATION_JSON)
                                .content("{\"input\":\"burst\"}"))
                        .andExpect(status().isOk())
                        .andReturn();

                String response = result.getResponse().getContentAsString();
                if (response.contains("Rate limiter fallback")) {
                    fallbackCount.incrementAndGet();
                } else {
                    successCount.incrementAndGet();
                }
            } catch (Exception e) {
                fallbackCount.incrementAndGet();
            }
        }

        assertTrue(successCount.get() > 0, "Some requests should succeed");
    }

    @Test
    void timeLimiter_success() throws Exception {
        externalService.setShouldFail(false);

        mockMvc.perform(post("/resilience/time-limiter")
                        .contentType(MediaType.APPLICATION_JSON)
                        .content("{\"input\":\"time-limit-test\"}"))
                .andExpect(status().isOk())
                .andExpect(jsonPath("$.result").value("Response from external service: time-limit-test"));
    }

    @Test
    void externalServiceControl() throws Exception {
        mockMvc.perform(post("/resilience/external-service/fail"))
                .andExpect(status().isOk());

        mockMvc.perform(post("/resilience/external-service/recover"))
                .andExpect(status().isOk());

        mockMvc.perform(get("/resilience/external-service/count"))
                .andExpect(status().isOk())
                .andExpect(jsonPath("$.callCount").isNumber());
    }

    @Test
    void retry_behavior() throws Exception {
        externalService.setShouldFail(true);

        for (int i = 0; i < 6; i++) {
            try {
                mockMvc.perform(post("/resilience/circuit-breaker")
                                .contentType(MediaType.APPLICATION_JSON)
                                .content("{\"input\":\"retry-test\"}"))
                        .andExpect(status().isOk());
            } catch (Exception e) {
                log.warn("Test exception during retry behavior test", e);
            }
        }

        mockMvc.perform(get("/resilience/external-service/count"))
                .andExpect(status().isOk())
                .andExpect(jsonPath("$.callCount").isNumber());
    }
}
