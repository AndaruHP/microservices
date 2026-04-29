# Design: Advanced Spring Boot Microservices Learning Path

## Overview

Multi-repo learning project untuk mendalami backend development dengan Spring Boot melalui 16 project standalone, masing-masing fokus ke teknologi/pattern spesifik. Target: pemahaman mendalam tentang distributed systems, async communication, microservices patterns, observability, dan infrastructure.

## Architecture

Setiap project adalah repository terpisah di bawah folder D:\Portofolio\microservices\.

## Project Breakdown

### Phase 1 — Async & Event-Driven

**1. spring-boot-kafka**
- Apache Kafka + Spring Kafka
- Producer/Consumer patterns, topic design & partitioning
- Consumer groups, exactly-once semantics

**2. spring-boot-rabbitmq**
- RabbitMQ + AMQP
- Work queues, pub/sub, RPC patterns
- Dead letter exchange, message durability

**3. spring-boot-websocket**
- WebSocket + STOMP + SockJS
- Redis Pub/Sub untuk multi-instance broadcast
- Presence tracking, multi-room chat

### Phase 2 — RPC & API Patterns

**4. spring-boot-grpc**
- gRPC + Protocol Buffers
- Unary, server/client/bidi streaming
- gRPC interceptors, TLS, grpc-gateway

**5. spring-boot-graphql**
- Spring GraphQL
- Schema-first, DataLoader, subscriptions via WebSocket
- Query federation

**6. spring-boot-sse**
- Server-Sent Events + WebFlux
- Real-time event feed, reconnection handling, backpressure

### Phase 3 — Microservices Patterns

**7. spring-boot-api-gateway**
- Spring Cloud Gateway
- Dynamic routing, request/response transformation
- Rate limiting, circuit breaker

**8. spring-boot-saga**
- Saga Pattern (choreography & orchestration)
- Transactional Outbox, Kafka event communication
- Compensation logic, failure handling

**9. spring-boot-cqrs**
- CQRS + Event Sourcing + Axon Framework
- Separate read/write models, event store, projection rebuild

### Phase 4 — Performance & Resilience

**10. spring-boot-redis-advanced**
- Redis + Redisson
- Distributed locks (Redlock), rate limiter
- Session sharing, Redis Pub/Sub

**11. spring-boot-resilience4j**
- Resilience4j
- Circuit breaker, bulkhead, retry, rate limiter, time limiter

**12. spring-boot-reactive**
- Spring WebFlux + Project Reactor
- Non-blocking I/O, backpressure, R2DBC

### Phase 5 — Observability & Infrastructure

**13. spring-boot-observability**
- Micrometer + Prometheus + Grafana
- Custom metrics, health indicators, alerting

**14. spring-boot-tracing**
- OpenTelemetry + Jaeger
- Context propagation, baggage, sampling

**15. spring-boot-testcontainers**
- Testcontainers + WireMock
- Containerized integration tests, contract testing

**16. spring-boot-multi-module**
- Maven/Gradle multi-module + Docker Compose
- Shared library patterns, cross-service testing

## Technology Stack (Common)

- Java 21 (LTS)
- Spring Boot 3.3+
- Maven atau Gradle
- Docker untuk infrastructure services

## Success Criteria

- Setiap project standalone, runnable
- README: teknologi, learning points, cara menjalankan, demo scenario
- Code clean, well-structured, Spring Boot best practices
- Integration test di project yang relevan

## Execution Strategy

- Berurutan per phase, bisa skip yang sudah dikuasai
- Setiap project standalone, no inter-project dependency
- Timeline: 1-2 project per week
