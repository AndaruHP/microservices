package com.example.testcontainers;

import com.example.testcontainers.model.Product;
import com.example.testcontainers.service.ProductService;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.test.context.DynamicPropertyRegistry;
import org.springframework.test.context.DynamicPropertySource;
import org.testcontainers.containers.PostgreSQLContainer;
import org.testcontainers.junit.jupiter.Container;
import org.testcontainers.junit.jupiter.Testcontainers;

import static org.assertj.core.api.Assertions.assertThat;

@SpringBootTest
@Testcontainers
class ProductServiceTest {

    @Container
    static PostgreSQLContainer<?> postgres = new PostgreSQLContainer<>("postgres:16-alpine")
        .withDatabaseName("testdb")
        .withUsername("testuser")
        .withPassword("testpass");

    @DynamicPropertySource
    static void configureProperties(DynamicPropertyRegistry registry) {
        registry.add("spring.datasource.url", postgres::getJdbcUrl);
        registry.add("spring.datasource.username", postgres::getUsername);
        registry.add("spring.datasource.password", postgres::getPassword);
    }

    @Autowired
    private ProductService productService;

    @Test
    void shouldCreateAndGetProduct() {
        Product product = new Product();
        product.setSku("SVC-001");
        product.setName("Service Test");
        product.setPrice(49.99);
        product.setStock(200);

        Product created = productService.createProduct(product);
        assertThat(created.getId()).isNotNull();
        assertThat(created.getSku()).isEqualTo("SVC-001");

        Product found = productService.getProductById(created.getId()).orElse(null);
        assertThat(found).isNotNull();
        assertThat(found.getName()).isEqualTo("Service Test");
    }

    @Test
    void shouldUpdateStock() {
        Product product = new Product();
        product.setSku("SVC-002");
        product.setName("Stock Test");
        product.setPrice(19.99);
        product.setStock(100);
        Product created = productService.createProduct(product);

        Product updated = productService.updateStock(created.getId(), 50);
        assertThat(updated.getStock()).isEqualTo(50);
    }
}
