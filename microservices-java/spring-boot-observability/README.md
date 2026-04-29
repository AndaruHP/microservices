# Spring Boot Observability

A Spring Boot application demonstrating production-grade observability with Micrometer, Prometheus, and Grafana. Includes custom metrics, health checks, SLA monitoring, and real-time dashboards.

## Quick Start

1. **Start the monitoring stack:**
   ```bash
   docker-compose up -d
   ```
   This starts Prometheus (http://localhost:9090) and Grafana (http://localhost:3000, admin/admin).

2. **Run the application:**
   ```bash
   mvn spring-boot:run
   ```
   The app starts on port **8091**.

3. **Open `test.http` in your IDE and run requests:**
   - IntelliJ: Click the green play button next to each request.
   - VS Code: Install the "REST Client" extension, then click "Send Request".

## Tech Stack

- **Spring Boot 3.x** — Application framework
- **Micrometer** — Application metrics facade
- **Prometheus** — Metrics collection and storage
- **Grafana** — Metrics visualization and dashboards
- **Spring Boot Actuator** — Production-ready endpoints

## What You'll Learn

- Custom metrics: counters, gauges, timers, and histograms
- Health checks with custom health indicators
- SLA monitoring with response time percentile tracking
- Prometheus scraping configuration
- Grafana dashboard creation and metric visualization

## API Endpoints

| Method | Path | Description |
|--------|------|-------------|
| `GET` | `/actuator/health` | Application health check |
| `GET` | `/actuator/prometheus` | Metrics in Prometheus format |
| `GET` | `/actuator/metrics` | List all available metrics |
| `GET` | `/actuator/metrics/{name}` | Specific metric details |
| `POST` | `/orders` | Create a new order |
| `GET` | `/orders/{id}` | Get order by ID |
| `GET` | `/orders/count` | Total order count |

## Demo

**Create an order:**
```bash
curl -X POST http://localhost:8091/orders \
  -H "Content-Type: application/json" \
  -d '{"productName":"Laptop","quantity":2,"price":999.99,"customerName":"John Doe"}'
```

**Check health:**
```bash
curl http://localhost:8091/actuator/health
```

**View Prometheus metrics:**
```bash
curl http://localhost:8091/actuator/prometheus
```

**Explore in Grafana:**
1. Open http://localhost:3000 (admin/admin)
2. Add Prometheus datasource: http://prometheus:9090
3. Import `grafana-dashboard.json` or build your own

## Project Structure

```
spring-boot-observability/
├── pom.xml
├── docker-compose.yml
├── prometheus.yml
├── test.http
└── src/
    ├── main/java/com/example/observability/
    │   ├── ObservabilityApplication.java
    │   ├── config/MetricsConfig.java
    │   ├── controller/OrderController.java
    │   ├── health/DatabaseHealthIndicator.java
    │   └── service/
    │       ├── MetricsService.java
    │       └── OrderService.java
    ├── main/resources/
    │   ├── application.yml
    │   └── grafana-dashboard.json
    └── test/java/com/example/observability/
        └── ObservabilityIntegrationTest.java
```
