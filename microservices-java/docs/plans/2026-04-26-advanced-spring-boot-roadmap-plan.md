# Advanced Spring Boot Microservices — Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build 16 standalone Spring Boot projects untuk mendalami advanced backend technologies dan microservices patterns.

**Architecture:** Multi-repo approach. Setiap project adalah Spring Boot application standalone dengan fokus ke 1-2 teknologi. Dikerjakan secara berurutan per phase.

**Tech Stack:** Java 21, Spring Boot 3.3+, Maven/Gradle, Docker, Kafka, RabbitMQ, gRPC, GraphQL, Redis, Resilience4j, WebFlux, Prometheus, OpenTelemetry, Testcontainers

---

## High-Level Execution Order

| Phase | Projects | Estimated Time |
|-------|----------|----------------|
| Phase 1 | Kafka, RabbitMQ, WebSocket | Week 1-2 |
| Phase 2 | gRPC, GraphQL, SSE | Week 2-3 |
| Phase 3 | API Gateway, Saga, CQRS | Week 3-4 |
| Phase 4 | Redis Advanced, Resilience4j, Reactive | Week 4-5 |
| Phase 5 | Observability, Tracing, Testcontainers, Multi-module | Week 5-6 |

## Per-Project Implementation Template

Setiap project mengikuti pattern yang sama:

1. **Bootstrap** — Spring Initializr project structure
2. **Core Implementation** — teknologi fokus + domain model
3. **Integration** — konfigurasi infrastructure (Docker, dependencies)
4. **Testing** — unit test + integration test
5. **Documentation** — README dengan learning points + demo scenario

---

## Phase 1 — Detailed Plan

### Task 1: spring-boot-kafka

**Files:**
- Create: spring-boot-kafka/pom.xml
- Create: spring-boot-kafka/src/main/java/com/example/kafka/ (package structure)
- Create: spring-boot-kafka/src/main/resources/application.yml
- Create: spring-boot-kafka/docker-compose.yml
- Test: spring-boot-kafka/src/test/java/com/example/kafka/

**Step 1: Bootstrap project dari Spring Initializr**

Generate project dengan dependencies:
- Spring for Apache Kafka
- Spring Web
- Lombok
- Spring Boot Starter Test

**Step 2: Buat docker-compose.yml untuk Kafka**

`yaml
services:
  zookeeper:
    image: confluentinc/cp-zookeeper:7.6.0
    environment:
      ZOOKEEPER_CLIENT_PORT: 2181
  kafka:
    image: confluentinc/cp-kafka:7.6.0
    depends_on: [zookeeper]
    ports: ['9092:9092']
    environment:
      KAFKA_BROKER_ID: 1
      KAFKA_ZOOKEEPER_CONNECT: zookeeper:2181
      KAFKA_ADVERTISED_LISTENERS: PLAINTEXT://localhost:9092
      KAFKA_OFFSETS_TOPIC_REPLICATION_FACTOR: 1
`

**Step 3: Implementasi Kafka Producer**

`java
@Service
@RequiredArgsConstructor
public class OrderEventProducer {
    private final KafkaTemplate<String, OrderEvent> kafkaTemplate;
    private static final String TOPIC = 'order-events';

    public void send(OrderEvent event) {
        kafkaTemplate.send(TOPIC, event.orderId(), event);
    }
}
`

**Step 4: Implementasi Kafka Consumer**

`java
@Service
public class OrderEventConsumer {
    @KafkaListener(topics = 'order-events', groupId = 'order-group')
    public void consume(OrderEvent event) {
        // process event
    }
}
`

**Step 5: Implementasi domain model + REST controller**

- OrderEvent record (orderId, type, timestamp, payload)
- OrderController dengan endpoint POST /orders untuk trigger producer

**Step 6: Konfigurasi application.yml**

`yaml
spring:
  kafka:
    bootstrap-servers: localhost:9092
    producer:
      key-serializer: org.apache.kafka.common.serialization.StringSerializer
      value-serializer: org.springframework.kafka.support.serializer.JsonSerializer
    consumer:
      key-deserializer: org.apache.kafka.common.serialization.StringDeserializer
      value-deserializer: org.springframework.kafka.support.serializer.JsonDeserializer
      properties:
        spring.json.trusted.packages: '*'
`

**Step 7: Integration test dengan EmbeddedKafka**

`java
@SpringBootTest
@DirtiesContext
class KafkaIntegrationTest {
    @Autowired
    private KafkaTemplate<String, OrderEvent> template;

    @KafkaListener(topic = 'order-events', groupId = 'test-group')
    void consume(OrderEvent event) { /* capture */ }

    @Test
    void shouldProduceAndConsume() { /* verify */ }
}
`

**Step 8: README**

- Teknologi: Apache Kafka, Spring Kafka
- Learning: Producer/Consumer, topic design, consumer groups
- Cara menjalankan: docker-compose up, lalu aplikasi
- Demo: POST /orders -> lihat event di consumer console

**Step 9: Commit**

---

### Task 2: spring-boot-rabbitmq

Sama pattern-nya dengan Kafka, ganti dengan:
- Spring AMQP + RabbitMQ dependency
- Exchange types: Direct, Topic, Fanout
- Queue declaration dengan @Bean
- Dead letter exchange configuration
- Message acknowledgment modes

---

### Task 3: spring-boot-websocket

**Files:**
- Create: spring-boot-websocket/pom.xml
- Create: spring-boot-websocket/src/main/java/com/example/websocket/
- Create: spring-boot-websocket/src/main/resources/static/index.html (demo client)
- Test: spring-boot-websocket/src/test/java/com/example/websocket/

**Step 1: Bootstrap** dengan dependencies:
- WebSocket
- Spring Web
- Lombok

**Step 2: Konfigurasi WebSocket**

`java
@Configuration
@EnableWebSocketMessageBroker
public class WebSocketConfig implements WebSocketMessageBrokerConfigurer {
    @Override
    public void configureMessageBroker(MessageBrokerRegistry config) {
        config.enableSimpleBroker('/topic', '/queue');
        config.setApplicationDestinationPrefixes('/app');
    }
}
`

**Step 3: Chat Controller**

`java
@Controller
@RequiredArgsConstructor
public class ChatController {
    @MessageMapping('/chat')
    @SendTo('/topic/messages')
    public ChatMessage handleChat(ChatMessage message) {
        return message;
    }
}
`

**Step 4: Multi-room support** dengan destination-based routing

**Step 5: Redis Pub/Sub** untuk multi-instance broadcast (optional)

**Step 6: Integration test dengan WebSocketTestTemplate**

**Step 7: README + demo HTML client**

**Step 8: Commit**

---

## Phase 2-5: High-Level Tasks

Setelah Phase 1 selesai, lanjut ke phase berikutnya dengan pattern yang sama:
1. Bootstrap project
2. Implementasi core technology
3. Integration test
4. README documentation
5. Commit

Detailed plan untuk setiap phase akan dibuat sebelum eksekusi phase tersebut.

---

## Execution Handoff

**Plan complete and saved to docs/plans/2026-04-26-advanced-spring-boot-roadmap-plan.md.**

**Two execution options:**

**1. Subagent-Driven (this session)** - Dispatch fresh subagent per task, review between tasks, fast iteration

**2. Parallel Session (separate)** - Open new session with executing-plans, batch execution with checkpoints

**Which approach?**
