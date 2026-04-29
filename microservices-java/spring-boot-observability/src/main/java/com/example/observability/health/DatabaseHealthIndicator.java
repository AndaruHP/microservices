package com.example.observability.health;

import lombok.extern.slf4j.Slf4j;
import org.springframework.boot.actuate.health.Health;
import org.springframework.boot.actuate.health.HealthIndicator;
import org.springframework.stereotype.Component;

import java.util.concurrent.atomic.AtomicBoolean;

@Component
@Slf4j
public class DatabaseHealthIndicator implements HealthIndicator {

    private final AtomicBoolean healthy = new AtomicBoolean(true);

    @Override
    public Health health() {
        if (healthy.get()) {
            return Health.up()
                .withDetail("database", "connected")
                .withDetail("pool_size", 10)
                .build();
        }
        return Health.down()
            .withDetail("database", "disconnected")
            .withException(new RuntimeException("Database unavailable"))
            .build();
        }

    public void setHealthy(boolean healthy) {
        this.healthy.set(healthy);
    }
}
