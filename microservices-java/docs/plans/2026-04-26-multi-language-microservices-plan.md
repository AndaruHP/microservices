# Multi-Language Microservices Learning Path — Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Create 64 standalone microservices learning projects across 4 languages (Go, Node.js, Ruby, Rust), mirroring the 16 Java projects.

**Architecture:** Each language gets its own root folder under D:\Portofolio\. Each folder contains 16 standalone projects, each focusing on one backend technology. Every project includes: source code, test.http, README.md, docker-compose.yml (if needed), and tests.

**Tech Stack:** Go (Gin, gRPC-go, Sarama, etc.), Node.js (Express, ws, kafkajs, etc.), Ruby (Sinatra, rdkafka-ruby, bunny, etc.), Rust (Axum, tonic, rdkafka, etc.)

---

## Directory Structure

\\\
D:\Portofolio\
├── microservices\              (Java — already done, 16 projects)
├── microservices-go\           (16 Go projects)
├── microservices-nodejs\       (16 Node.js projects)
├── microservices-ruby\         (16 Ruby projects)
└── microservices-rust\         (16 Rust projects)
\\\

## Technology Mapping

### Go (microservices-go)

| # | Project | HTTP | Key Libraries |
|---|---------|------|---------------|
| 1 | go-kafka | Gin | confluent-kafka-go |
| 2 | go-rabbitmq | Gin | github.com/rabbitmq/amqp091-go |
| 3 | go-websocket | Gin | gorilla/websocket |
| 4 | go-grpc | Gin + grpc-go | google.golang.org/grpc |
| 5 | go-graphql | Gin | 99designs/gqlgen |
| 6 | go-sse | Gin | native http.SSE |
| 7 | go-api-gateway | Gin | gorilla/mux + middleware |
| 8 | go-saga | Gin | confluent-kafka-go + outbox |
| 9 | go-cqrs | Gin | manual CQRS |
| 10 | go-redis-advanced | Gin | go-redis/redis/v9 |
| 11 | go-resilience | Gin | sony/gobreaker + rate |
| 12 | go-reactive | Gin | goroutines + channels |
| 13 | go-observability | Gin | prometheus/client_golang + otel |
| 14 | go-tracing | Gin | go.opentelemetry.io/otel |
| 15 | go-testcontainers | Gin | testcontainers/testcontainers-go |
| 16 | go-multi-service | Gin | Go workspaces + Docker Compose |

### Node.js (microservices-nodejs)

| # | Project | HTTP | Key Libraries |
|---|---------|------|---------------|
| 1 | nodejs-kafka | Express | kafkajs |
| 2 | nodejs-rabbitmq | Express | amqplib |
| 3 | nodejs-websocket | Express | ws |
| 4 | nodejs-grpc | Express | @grpc/grpc-js |
| 5 | nodejs-graphql | Express | graphql + apollo-server-express |
| 6 | nodejs-sse | Express | native SSE |
| 7 | nodejs-api-gateway | Express | http-proxy-middleware |
| 8 | nodejs-saga | Express | kafkajs + outbox |
| 9 | nodejs-cqrs | Express | manual CQRS |
| 10 | nodejs-redis-advanced | Express | ioredis |
| 11 | nodejs-resilience | Express | opossum |
| 12 | nodejs-reactive | Express | native async/await |
| 13 | nodejs-observability | Express | prom-client + otel |
| 14 | nodejs-tracing | Express | @opentelemetry/api |
| 15 | nodejs-testcontainers | Express | testcontainers-node |
| 16 | nodejs-multi-service | Express | monorepo + Docker Compose |

### Ruby (microservices-ruby)

| # | Project | HTTP | Key Libraries |
|---|---------|------|---------------|
| 1 | ruby-kafka | Sinatra | rdkafka (ruby-rdkafka) |
| 2 | ruby-rabbitmq | Sinatra | bunny |
| 3 | ruby-websocket | Sinatra | faye-websocket-ruby |
| 4 | ruby-grpc | Sinatra + grpc | grpc |
| 5 | ruby-graphql | Sinatra | graphql-ruby |
| 6 | ruby-sse | Sinatra | native SSE |
| 7 | ruby-api-gateway | Sinatra | rack-proxy |
| 8 | ruby-saga | Sinatra | rdkafka + outbox |
| 9 | ruby-cqrs | Sinatra | manual CQRS |
| 10 | ruby-redis-advanced | Sinatra | redis |
| 11 | ruby-resilience | Sinatra | rubinius-breaker |
| 12 | ruby-reactive | Sinatra | async gem |
| 13 | ruby-observability | Sinatra | prometheus-client + otel |
| 14 | ruby-tracing | Sinatra | opentelemetry-sdk |
| 15 | ruby-testcontainers | Sinatra | testcontainers + rspec |
| 16 | ruby-multi-service | Sinatra | monorepo + Docker Compose |

### Rust (microservices-rust)

| # | Project | HTTP | Key Libraries |
|---|---------|------|---------------|
| 1 | rust-kafka | Axum | rdkafka + tokio |
| 2 | rust-rabbitmq | Axum | lapin + tokio |
| 3 | rust-websocket | Axum | tokio-tungstenite |
| 4 | rust-grpc | Axum + tonic | tonic + prost |
| 5 | rust-graphql | Axum | async-graphql |
| 6 | rust-sse | Axum | native SSE (axum::sse) |
| 7 | rust-api-gateway | Axum | tower + tower-http |
| 8 | rust-saga | Axum | rdkafka + outbox |
| 9 | rust-cqrs | Axum | manual CQRS |
| 10 | rust-redis-advanced | Axum | redis + deadpool |
| 11 | rust-resilience | Axum | circuit-breaker crate |
| 12 | rust-reactive | Axum | tokio + futures |
| 13 | rust-observability | Axum | prometheus + otel |
| 14 | rust-tracing | Axum | opentelemetry + tracing |
| 15 | rust-testcontainers | Axum | testcontainers + tokio-test |
| 16 | rust-multi-service | Axum | Cargo workspace + Docker Compose |

---

## Execution Strategy

64 projects total. Execution via **parallel subagents** — 4 languages × 4 agents per language = 16 parallel agents.

### Phase 1: Go (microservices-go)
- Agent 1: go-kafka, go-rabbitmq, go-websocket, go-grpc
- Agent 2: go-graphql, go-sse, go-api-gateway, go-saga
- Agent 3: go-cqrs, go-redis-advanced, go-resilience, go-reactive
- Agent 4: go-observability, go-tracing, go-testcontainers, go-multi-service

### Phase 2: Node.js (microservices-nodejs)
- Agent 5: nodejs-kafka, nodejs-rabbitmq, nodejs-websocket, nodejs-grpc
- Agent 6: nodejs-graphql, nodejs-sse, nodejs-api-gateway, nodejs-saga
- Agent 7: nodejs-cqrs, nodejs-redis-advanced, nodejs-resilience, nodejs-reactive
- Agent 8: nodejs-observability, nodejs-tracing, nodejs-testcontainers, nodejs-multi-service

### Phase 3: Ruby (microservices-ruby)
- Agent 9: ruby-kafka, ruby-rabbitmq, ruby-websocket, ruby-grpc
- Agent 10: ruby-graphql, ruby-sse, ruby-api-gateway, ruby-saga
- Agent 11: ruby-cqrs, ruby-redis-advanced, ruby-resilience, ruby-reactive
- Agent 12: ruby-observability, ruby-tracing, ruby-testcontainers, ruby-multi-service

### Phase 4: Rust (microservices-rust)
- Agent 13: rust-kafka, rust-rabbitmq, rust-websocket, rust-grpc
- Agent 14: rust-graphql, rust-sse, rust-api-gateway, rust-saga
- Agent 15: rust-cqrs, rust-redis-advanced, rust-resilience, rust-reactive
- Agent 16: rust-observability, rust-tracing, rust-testcontainers, rust-multi-service

## Per-Project Template

Each project follows this structure:

\\\
<project-name>/
├── README.md              # Quick start, tech stack, learning points, API table, demo
├── test.http              # HTTP client test file
├── docker-compose.yml     # If external services needed
└── src/ or lib/           # Language-appropriate source layout
    └── (language-specific files)
\\\

Each project includes:
- Idiomatic project scaffolding (go mod, package.json, Gemfile, Cargo.toml)
- Main entry point
- All API endpoints from the corresponding Java project
- test.http with all endpoints + run instructions
- README.md with Quick Start (docker-compose → run → test.http), Tech Stack, What You'll Learn, API Endpoints table, Demo, Project Structure
- Tests (language-appropriate: go test, jest, rspec, cargo test)
- Error handling
- Logging

---

## Task Breakdown

### Task Group A: Go Projects (16 projects)

Each Go project uses:
- **HTTP:** Gin framework
- **Build:** go mod
- **Test:** go test / testcontainers-go
- **Port:** Same as Java equivalent

### Task Group B: Node.js Projects (16 projects)

Each Node.js project uses:
- **HTTP:** Express
- **Build:** npm / package.json
- **Test:** jest
- **Port:** Same as Java equivalent

### Task Group C: Ruby Projects (16 projects)

Each Ruby project uses:
- **HTTP:** Sinatra
- **Build:** Bundler / Gemfile
- **Test:** rspec
- **Port:** Same as Java equivalent

### Task Group D: Rust Projects (16 projects)

Each Rust project uses:
- **HTTP:** Axum
- **Build:** Cargo / Cargo.toml
- **Test:** cargo test / testcontainers
- **Port:** Same as Java equivalent

---

## Plan Complete

**Plan saved to:** \docs/plans/2026-04-26-multi-language-microservices-plan.md\

**Two execution options:**

**1. Subagent-Driven (this session)** - Dispatch 16 parallel subagents (4 per language), review after each language batch

**2. Sequential Language-by-Language** - Execute one language at a time with review between each

**Which approach?**
