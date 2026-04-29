package com.example.saga;

import com.example.saga.model.Order;
import com.example.saga.model.OrderStatus;
import com.example.saga.repository.OrderRepository;
import com.example.saga.service.SagaService;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.boot.test.web.client.TestRestTemplate;
import org.springframework.boot.test.web.server.LocalServerPort;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.test.context.DynamicPropertyRegistry;
import org.springframework.test.context.DynamicPropertySource;
import org.testcontainers.containers.PostgreSQLContainer;
import org.testcontainers.junit.jupiter.Container;
import org.testcontainers.junit.jupiter.Testcontainers;

import java.math.BigDecimal;
import java.util.Map;

import static org.assertj.core.api.Assertions.assertThat;

@SpringBootTest(
    webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT,
    properties = {
        "saga.kafka.enabled=false"
    }
)
@Testcontainers
class SagaIntegrationTest {

    @Container
    static PostgreSQLContainer<?> postgres = new PostgreSQLContainer<>("postgres:16")
        .withDatabaseName("saga")
        .withUsername("saga")
        .withPassword("saga");

    @DynamicPropertySource
    static void configureProperties(DynamicPropertyRegistry registry) {
        registry.add("spring.datasource.url", postgres::getJdbcUrl);
        registry.add("spring.datasource.username", postgres::getUsername);
        registry.add("spring.datasource.password", postgres::getPassword);
    }

    @LocalServerPort
    private int port;

    @Autowired
    private TestRestTemplate restTemplate;

    @Autowired
    private OrderRepository orderRepository;

    @Autowired
    private SagaService sagaService;

    @Test
    void contextLoads() {
        assertThat(postgres.isRunning()).isTrue();
    }

    @Test
    void createOrder_sagaCompletesSuccessfully() {
        Order order = sagaService.createOrder("John Doe", "Laptop", 2, new BigDecimal("1999.99"));

        assertThat(order).isNotNull();
        assertThat(order.getOrderId()).isNotNull();
        assertThat(order.getCustomer()).isEqualTo("John Doe");
        assertThat(order.getItem()).isEqualTo("Laptop");
        assertThat(order.getQuantity()).isEqualTo(2);
        assertThat(order.getTotalAmount()).isEqualByComparingTo(new BigDecimal("1999.99"));
        assertThat(order.getStatus()).isEqualTo(OrderStatus.SHIPPED);
    }

    @Test
    void createOrder_viaRestApi() {
        Map<String, Object> request = Map.of(
            "customer", "Jane Smith",
            "item", "Phone",
            "quantity", 1,
            "totalAmount", "699.99"
        );

        ResponseEntity<Map> response = restTemplate.postForEntity(
            "/orders", request, Map.class);

        assertThat(response.getStatusCode()).isEqualTo(HttpStatus.OK);
        assertThat(response.getBody()).containsKeys("orderId", "status");
        assertThat(response.getBody().get("status")).isEqualTo("SHIPPED");
    }

    @Test
    void getOrder_returnsOrder() {
        Order created = sagaService.createOrder("Test User", "Tablet", 1, new BigDecimal("499.99"));

        ResponseEntity<Map> response = restTemplate.getForEntity(
            "/orders/" + created.getOrderId(), Map.class);

        assertThat(response.getStatusCode()).isEqualTo(HttpStatus.OK);
        assertThat(response.getBody()).containsEntry("customer", "Test User");
        assertThat(response.getBody()).containsEntry("item", "Tablet");
    }

    @Test
    void getOrder_notFound() {
        ResponseEntity<Map> response = restTemplate.getForEntity(
            "/orders/nonexistent-id", Map.class);

        assertThat(response.getStatusCode()).isEqualTo(HttpStatus.NOT_FOUND);
    }
}
