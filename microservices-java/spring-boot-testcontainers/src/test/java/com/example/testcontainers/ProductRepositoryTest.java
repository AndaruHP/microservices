package com.example.testcontainers;

import com.example.testcontainers.model.Product;
import com.example.testcontainers.repository.ProductRepository;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.jdbc.AutoConfigureTestDatabase;
import org.springframework.boot.test.autoconfigure.orm.jpa.DataJpaTest;
import org.springframework.boot.test.autoconfigure.orm.jpa.TestEntityManager;
import org.springframework.test.context.DynamicPropertyRegistry;
import org.springframework.test.context.DynamicPropertySource;
import org.testcontainers.containers.PostgreSQLContainer;
import org.testcontainers.junit.jupiter.Container;
import org.testcontainers.junit.jupiter.Testcontainers;

import static org.assertj.core.api.Assertions.assertThat;
import static org.assertj.core.api.Assertions.assertThatThrownBy;

@DataJpaTest
@AutoConfigureTestDatabase(replace = AutoConfigureTestDatabase.Replace.NONE)
@Testcontainers
class ProductRepositoryTest {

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
    private ProductRepository productRepository;

    @Autowired
    private TestEntityManager entityManager;

    @Test
    void shouldSaveAndFindProduct() {
        Product product = new Product();
        product.setSku("TEST-001");
        product.setName("Test Product");
        product.setPrice(29.99);
        product.setStock(100);
        entityManager.persist(product);
        entityManager.flush();

        Product found = productRepository.findBySku("TEST-001").orElse(null);
        assertThat(found).isNotNull();
        assertThat(found.getName()).isEqualTo("Test Product");
        assertThat(found.getPrice()).isEqualTo(29.99);
    }

    @Test
    void shouldReturnEmptyForNonExistentSku() {
        assertThat(productRepository.findBySku("NON-EXISTENT")).isEmpty();
    }

    @Test
    void shouldDeleteProduct() {
        Product product = new Product();
        product.setSku("TEST-002");
        product.setName("Delete Me");
        product.setPrice(9.99);
        product.setStock(50);
        entityManager.persistAndFlush(product);

        productRepository.delete(product);
        assertThat(productRepository.findBySku("TEST-002")).isEmpty();
    }

    @Test
    void shouldRejectDuplicateSku() {
        Product product1 = new Product();
        product1.setSku("DUP-001");
        product1.setName("First");
        product1.setPrice(10.0);
        product1.setStock(5);
        entityManager.persistAndFlush(product1);

        Product product2 = new Product();
        product2.setSku("DUP-001");
        product2.setName("Second");
        product2.setPrice(20.0);
        product2.setStock(10);

        assertThatThrownBy(() -> entityManager.persistAndFlush(product2))
            .isInstanceOf(Exception.class);
    }
}
