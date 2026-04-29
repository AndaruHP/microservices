package com.example.tracing;

import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.boot.test.mock.mockito.MockBean;
import org.springframework.context.annotation.Import;
import org.springframework.http.MediaType;
import org.springframework.test.web.servlet.MockMvc;
import org.springframework.test.web.servlet.MvcResult;

import com.fasterxml.jackson.databind.ObjectMapper;

import java.util.Map;

import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.get;
import static org.springframework.test.web.servlet.request.MockMvcRequestBuilders.post;
import static org.springframework.test.web.servlet.result.MockMvcResultMatchers.jsonPath;
import static org.springframework.test.web.servlet.result.MockMvcResultMatchers.status;

@SpringBootTest
@AutoConfigureMockMvc
@Import(TestTracingConfig.class)
class TracingIntegrationTest {

    @Autowired
    private MockMvc mockMvc;

    @Autowired
    private ObjectMapper objectMapper;

    @MockBean
    private com.example.tracing.interceptor.TracingInterceptor tracingInterceptor;

    @Test
    void contextLoads() {
    }

    @Test
    void testCreateOrder() throws Exception {
        Map<String, Object> request = Map.of(
            "item", "Laptop",
            "quantity", 1
        );

        mockMvc.perform(post("/orders")
                .contentType(MediaType.APPLICATION_JSON)
                .content(objectMapper.writeValueAsString(request)))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$.orderId").exists())
            .andExpect(jsonPath("$.item").value("Laptop"))
            .andExpect(jsonPath("$.quantity").value(1))
            .andExpect(jsonPath("$.status").value("COMPLETED"));
    }

    @Test
    void testGetOrderNotFound() throws Exception {
        mockMvc.perform(get("/orders/non-existent-id"))
            .andExpect(status().isNotFound());
    }

    @Test
    void testCreateAndRetrieveOrder() throws Exception {
        Map<String, Object> request = Map.of(
            "item", "Phone",
            "quantity", 2
        );

        MvcResult result = mockMvc.perform(post("/orders")
                .contentType(MediaType.APPLICATION_JSON)
                .content(objectMapper.writeValueAsString(request)))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$.status").value("COMPLETED"))
            .andReturn();

        Map<String, Object> response = objectMapper.readValue(
            result.getResponse().getContentAsString(),
            Map.class
        );
        String orderId = (String) response.get("orderId");

        mockMvc.perform(get("/orders/" + orderId))
            .andExpect(status().isOk())
            .andExpect(jsonPath("$.orderId").value(orderId))
            .andExpect(jsonPath("$.item").value("Phone"))
            .andExpect(jsonPath("$.quantity").value(2));
    }

    @Test
    void testHealthEndpoint() throws Exception {
        mockMvc.perform(get("/actuator/health"))
            .andExpect(status().isOk());
    }
}
