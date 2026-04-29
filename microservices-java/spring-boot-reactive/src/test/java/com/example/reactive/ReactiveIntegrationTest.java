package com.example.reactive;

import com.example.reactive.model.User;
import com.example.reactive.repository.UserRepository;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.web.reactive.AutoConfigureWebTestClient;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.http.MediaType;
import org.springframework.r2dbc.core.DatabaseClient;
import org.springframework.test.context.DynamicPropertyRegistry;
import org.springframework.test.context.DynamicPropertySource;
import org.springframework.test.web.reactive.server.WebTestClient;
import org.testcontainers.containers.PostgreSQLContainer;
import org.testcontainers.utility.DockerImageName;
import reactor.core.publisher.Flux;
import reactor.core.publisher.Mono;
import reactor.test.StepVerifier;

import java.time.Duration;
import java.util.List;

import static org.assertj.core.api.Assertions.assertThat;

@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
@AutoConfigureWebTestClient
class ReactiveIntegrationTest {

    static PostgreSQLContainer<?> postgres = new PostgreSQLContainer<>(
        DockerImageName.parse("postgres:16")
    )
        .withDatabaseName("reactive")
        .withUsername("reactive")
        .withPassword("reactive");

    static {
        postgres.start();
    }

    @DynamicPropertySource
    static void configureProperties(DynamicPropertyRegistry registry) {
        registry.add("spring.r2dbc.url", () ->
            "r2dbc:postgresql://" + postgres.getHost() + ":" + postgres.getMappedPort(5432) + "/reactive");
        registry.add("spring.r2dbc.username", postgres::getUsername);
        registry.add("spring.r2dbc.password", postgres::getPassword);
    }

    @Autowired
    private WebTestClient webTestClient;

    @Autowired
    private UserRepository userRepository;

    @Autowired
    private DatabaseClient databaseClient;

    @BeforeEach
    void setUp() {
        databaseClient.sql("CREATE TABLE IF NOT EXISTS users (id BIGSERIAL PRIMARY KEY, name VARCHAR(255) NOT NULL, email VARCHAR(255) NOT NULL)")
            .fetch().rowsUpdated()
            .block(Duration.ofSeconds(5));
        userRepository.deleteAll().block(Duration.ofSeconds(5));
    }

    @AfterEach
    void tearDown() {
        userRepository.deleteAll().block(Duration.ofSeconds(5));
    }

    @Test
    void contextLoads() {
    }

    @Test
    void testCreateAndGetUser() {
        User user = new User(null, "John Doe", "john@example.com");

        User created = webTestClient.post()
            .uri("/users")
            .contentType(MediaType.APPLICATION_JSON)
            .bodyValue(user)
            .exchange()
            .expectStatus().isCreated()
            .expectBody(User.class)
            .value(result -> {
                assertThat(result.name()).isEqualTo("John Doe");
                assertThat(result.email()).isEqualTo("john@example.com");
                assertThat(result.id()).isNotNull();
            })
            .returnResult()
            .getResponseBody();

        assertThat(created).isNotNull();

        webTestClient.get()
            .uri("/users/{id}", created.id())
            .exchange()
            .expectStatus().isOk()
            .expectBody(User.class)
            .value(result -> assertThat(result.name()).isEqualTo("John Doe"));
    }

    @Test
    void testGetAllUsers() {
        userRepository.save(new User(null, "Alice", "alice@example.com")).block(Duration.ofSeconds(5));
        userRepository.save(new User(null, "Bob", "bob@example.com")).block(Duration.ofSeconds(5));

        webTestClient.get()
            .uri("/users")
            .exchange()
            .expectStatus().isOk()
            .expectBodyList(User.class)
            .hasSize(2);
    }

    @Test
    void testUpdateUser() {
        User created = userRepository.save(new User(null, "Old Name", "old@example.com")).block(Duration.ofSeconds(5));
        assertThat(created).isNotNull();

        User updated = new User(created.id(), "New Name", "new@example.com");

        webTestClient.put()
            .uri("/users/{id}", created.id())
            .contentType(MediaType.APPLICATION_JSON)
            .bodyValue(updated)
            .exchange()
            .expectStatus().isOk()
            .expectBody(User.class)
            .value(result -> {
                assertThat(result.name()).isEqualTo("New Name");
                assertThat(result.email()).isEqualTo("new@example.com");
            });
    }

    @Test
    void testDeleteUser() {
        User created = userRepository.save(new User(null, "ToDelete", "delete@example.com")).block(Duration.ofSeconds(5));
        assertThat(created).isNotNull();

        webTestClient.delete()
            .uri("/users/{id}", created.id())
            .exchange()
            .expectStatus().isNoContent();

        webTestClient.get()
            .uri("/users/{id}", created.id())
            .exchange()
            .expectStatus().isNotFound();
    }

    @Test
    void testSearchUsers() {
        userRepository.save(new User(null, "Alice Smith", "alice@example.com")).block(Duration.ofSeconds(5));
        userRepository.save(new User(null, "Bob Jones", "bob@example.com")).block(Duration.ofSeconds(5));

        webTestClient.get()
            .uri(uriBuilder -> uriBuilder.path("/users/search").queryParam("keyword", "Alice").build())
            .exchange()
            .expectStatus().isOk()
            .expectBodyList(User.class)
            .hasSize(1)
            .value(users -> assertThat(users.get(0).name()).contains("Alice"));
    }

    @Test
    void testGetUserCount() {
        userRepository.save(new User(null, "User1", "user1@example.com")).block(Duration.ofSeconds(5));
        userRepository.save(new User(null, "User2", "user2@example.com")).block(Duration.ofSeconds(5));
        userRepository.save(new User(null, "User3", "user3@example.com")).block(Duration.ofSeconds(5));

        webTestClient.get()
            .uri("/users/count")
            .exchange()
            .expectStatus().isOk()
            .expectBody()
            .jsonPath("$.count").isEqualTo(3);
    }

    @Test
    void testStreamUsersWithBackpressure() {
        Flux<User> users = Flux.range(1, 10)
            .flatMap(i -> userRepository.save(new User(null, "StreamUser" + i, "stream" + i + "@example.com")));
        users.blockLast(Duration.ofSeconds(10));

        webTestClient.get()
            .uri("/users/stream")
            .accept(MediaType.TEXT_EVENT_STREAM)
            .exchange()
            .expectStatus().isOk()
            .expectBodyList(User.class)
            .hasSize(10);
    }

    @Test
    void testReactiveRepositoryOperations() {
        Mono<User> saved = userRepository.save(new User(null, "Reactive User", "reactive@example.com"));

        StepVerifier.create(saved)
            .consumeNextWith(user -> {
                assertThat(user.id()).isNotNull();
                assertThat(user.name()).isEqualTo("Reactive User");
            })
            .expectComplete()
            .verify();

        StepVerifier.create(userRepository.findByName("Reactive User"))
            .consumeNextWith(user -> assertThat(user.email()).isEqualTo("reactive@example.com"))
            .expectComplete()
            .verify();
    }

    @Test
    void testBackpressureStrategy() {
        Flux<User> fastFlux = Flux.range(1, 100)
            .map(i -> new User((long) i, "User" + i, "user" + i + "@example.com"));

        StepVerifier.create(fastFlux
                .onBackpressureBuffer(10, dropped ->
                    assertThat(dropped).isInstanceOf(User.class)))
            .expectNextCount(100)
            .verifyComplete();
    }

    @Test
    void testFunctionalEndpoints() {
        userRepository.save(new User(null, "Functional User", "functional@example.com")).block(Duration.ofSeconds(5));

        webTestClient.get()
            .uri("/api/users")
            .exchange()
            .expectStatus().isOk()
            .expectBodyList(User.class)
            .hasSize(1);
    }

    @Test
    void testGetUserNotFound() {
        webTestClient.get()
            .uri("/users/9999")
            .exchange()
            .expectStatus().isNotFound();
    }

    @Test
    void testCreateBulkUsers() {
        List<User> users = List.of(
            new User(null, "Bulk1", "bulk1@example.com"),
            new User(null, "Bulk2", "bulk2@example.com"),
            new User(null, "Bulk3", "bulk3@example.com")
        );

        webTestClient.post()
            .uri("/users/bulk")
            .contentType(MediaType.APPLICATION_JSON)
            .bodyValue(users)
            .exchange()
            .expectStatus().isOk()
            .expectBodyList(User.class)
            .hasSize(3);
    }

    @Test
    void testFindByEmailContaining() {
        userRepository.save(new User(null, "Test User", "test@company.com")).block(Duration.ofSeconds(5));
        userRepository.save(new User(null, "Another User", "another@company.com")).block(Duration.ofSeconds(5));
        userRepository.save(new User(null, "Other User", "other@personal.com")).block(Duration.ofSeconds(5));

        StepVerifier.create(userRepository.findByEmailContaining("company.com"))
            .expectNextCount(2)
            .verifyComplete();
    }
}
