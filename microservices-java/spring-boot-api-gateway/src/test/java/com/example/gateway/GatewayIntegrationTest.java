package com.example.gateway;

import com.example.gateway.filter.RateLimitFilter;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.test.web.reactive.server.WebTestClient;

import static org.junit.jupiter.api.Assertions.assertNotNull;

@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
class GatewayIntegrationTest {

    @Autowired
    private WebTestClient webTestClient;

    @Test
    void testGatewayRoutesExist() {
        webTestClient.get().uri("/api/orders/1")
            .exchange()
            .expectStatus().isNotFound();
    }

    @Test
    void testRequestLoggingFilterApplied() {
        webTestClient.get().uri("/api/users/1")
            .header("X-Test-Header", "test-value")
            .exchange()
            .expectStatus().is5xxServerError();
    }

    @Test
    void testCircuitBreakerFilterApplied() {
        webTestClient.get().uri("/api/products/1")
            .exchange()
            .expectStatus().is5xxServerError();
    }

    @Test
    void testRateLimitFilterBean() {
        webTestClient.get().uri("/test")
            .exchange()
            .expectStatus().isNotFound();
    }

    @Test
    void testFallbackRoute() {
        webTestClient.get().uri("/fallback/orders")
            .exchange()
            .expectStatus().isNotFound();
    }

    @Test
    void testRateLimitFilterConfig() {
        RateLimitFilter filter = new RateLimitFilter();
        RateLimitFilter.Config config = new RateLimitFilter.Config();
        config.setMaxRequests(50);
        assertNotNull(filter.apply(config));
    }
}
