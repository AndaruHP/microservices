package com.example.testcontainers;

import com.example.testcontainers.service.ExternalCatalogService;
import com.github.tomakehurst.wiremock.client.WireMock;
import com.github.tomakehurst.wiremock.junit5.WireMockTest;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.autoconfigure.EnableAutoConfiguration;
import org.springframework.boot.autoconfigure.jdbc.DataSourceAutoConfiguration;
import org.springframework.boot.autoconfigure.jdbc.DataSourceTransactionManagerAutoConfiguration;
import org.springframework.boot.autoconfigure.orm.jpa.HibernateJpaAutoConfiguration;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.test.context.DynamicPropertyRegistry;
import org.springframework.test.context.DynamicPropertySource;

import java.util.Map;

import static com.github.tomakehurst.wiremock.client.WireMock.*;
import static org.assertj.core.api.Assertions.assertThat;

@SpringBootTest(
    classes = ExternalCatalogService.class,
    properties = {
        "spring.autoconfigure.exclude=" +
            "org.springframework.boot.autoconfigure.jdbc.DataSourceAutoConfiguration," +
            "org.springframework.boot.autoconfigure.orm.jpa.HibernateJpaAutoConfiguration," +
            "org.springframework.boot.autoconfigure.jdbc.DataSourceTransactionManagerAutoConfiguration"
    }
)
@WireMockTest(httpPort = 8093)
// Static port 8093 is intentional: ExternalCatalogService constructs its own RestTemplate
// with a hardcoded URL, so we need a predictable port for the test to connect.
class ExternalCatalogWireMockTest {

    @DynamicPropertySource
    static void configureProperties(DynamicPropertyRegistry registry) {
        registry.add("catalog.url", () -> "http://localhost:8093");
    }

    @Autowired
    private ExternalCatalogService catalogService;

    @Test
    void shouldFetchCatalogProduct() {
        stubFor(WireMock.get(urlEqualTo("/api/catalog/WM-001"))
            .willReturn(aResponse()
                .withHeader("Content-Type", "application/json")
                .withBody("{\"sku\":\"WM-001\",\"name\":\"WireMock Product\",\"price\":39.99}")));

        Map<String, Object> result = catalogService.getCatalogProduct("WM-001");
        assertThat(result).isNotNull();
        assertThat(result.get("sku")).isEqualTo("WM-001");
        assertThat(result.get("name")).isEqualTo("WireMock Product");

        verify(getRequestedFor(urlEqualTo("/api/catalog/WM-001")));
    }

    @Test
    void shouldHandleCatalogNotFound() {
        stubFor(WireMock.get(urlEqualTo("/api/catalog/NOT-FOUND"))
            .willReturn(aResponse()
                .withStatus(404)));

        Map<String, Object> result = catalogService.getCatalogProduct("NOT-FOUND");
        assertThat(result).isNull();

        verify(getRequestedFor(urlEqualTo("/api/catalog/NOT-FOUND")));
    }
}
