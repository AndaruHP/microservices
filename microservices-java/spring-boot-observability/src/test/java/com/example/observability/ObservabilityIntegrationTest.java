package com.example.observability;

import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.boot.test.web.client.TestRestTemplate;
import org.springframework.boot.test.web.server.LocalServerPort;
import org.springframework.http.ResponseEntity;
import org.springframework.test.web.servlet.MockMvc;

import java.util.Map;

import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.get;
import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.post;
import static org.springframework.test.web.servlet.result.MockMvcResultMatchers.*;

@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
@AutoConfigureMockMvc
class ObservabilityIntegrationTest {

    @Autowired
    private MockMvc mockMvc;

    @Autowired
    private TestRestTemplate restTemplate;

    @LocalServerPort
    private int port;

    @Test
    void contextLoads() {
    }

    @Test
    void healthEndpointReturnsUp() throws Exception {
        mockMvc.perform(get("/actuator/health"))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$.status").value("UP"))
            .andExpect(jsonPath("$.components.database.status").value("UP"))
            .andExpect(jsonPath("$.components.database.details.database").value("connected"))
            .andExpect(jsonPath("$.components.database.details.pool_size").value(10));
    }

    @Test
    void metricsEndpointReturnsMetrics() throws Exception {
        mockMvc.perform(get("/actuator/metrics"))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$.names").isArray());
    }

    @Test
    void prometheusEndpointReturnsMetrics() {
        ResponseEntity<String> response = restTemplate.getForEntity(
            "http://localhost:" + port + "/actuator/prometheus", String.class);
        org.assertj.core.api.Assertions.assertThat(response.getStatusCode().value()).isEqualTo(200);
        org.assertj.core.api.Assertions.assertThat(response.getBody())
            .contains("http_requests_total");
    }

    @Test
    void createOrderReturnsCreatedOrder() throws Exception {
        mockMvc.perform(post("/orders")
                .contentType("application/json")
                .content("{\"item\":\"test-item\",\"quantity\":5}"))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$.orderId").isNotEmpty())
            .andExpect(jsonPath("$.item").value("test-item"))
            .andExpect(jsonPath("$.quantity").value(5))
            .andExpect(jsonPath("$.status").value("CREATED"));
    }

    @Test
    void getOrderReturnsNotFoundForUnknownId() throws Exception {
        mockMvc.perform(get("/orders/nonexistent-id"))
            .andExpect(status().isNotFound());
    }

    @Test
    void getOrderCountReturnsZeroInitially() throws Exception {
        mockMvc.perform(get("/orders/count"))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$.count").value(0));
    }

    @Test
    void metricsTrackRequests() throws Exception {
        mockMvc.perform(post("/orders")
                .contentType("application/json")
                .content("{\"item\":\"metric-test\",\"quantity\":1}"));

        ResponseEntity<String> response = restTemplate.getForEntity(
            "http://localhost:" + port + "/actuator/prometheus", String.class);
        org.assertj.core.api.Assertions.assertThat(response.getStatusCode().value()).isEqualTo(200);
        org.assertj.core.api.Assertions.assertThat(response.getBody())
            .contains("http_requests_total")
            .contains("http_request_duration");
    }

    @Test
    void infoEndpointReturnsApplicationInfo() throws Exception {
        mockMvc.perform(get("/actuator/info"))
            .andExpect(status().isOk());
    }
}
