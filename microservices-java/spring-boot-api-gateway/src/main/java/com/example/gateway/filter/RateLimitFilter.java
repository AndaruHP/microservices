package com.example.gateway.filter;

import lombok.extern.slf4j.Slf4j;
import org.springframework.cloud.gateway.filter.GatewayFilter;
import org.springframework.cloud.gateway.filter.factory.AbstractGatewayFilterFactory;
import org.springframework.http.HttpStatus;
import org.springframework.stereotype.Component;
import reactor.core.publisher.Mono;

import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicInteger;

@Component
@Slf4j
public class RateLimitFilter extends AbstractGatewayFilterFactory<RateLimitFilter.Config> {

    private final Map<String, AtomicInteger> requestCounts = new ConcurrentHashMap<>();
    private final Map<String, Long> lastResetTime = new ConcurrentHashMap<>();
    private static final long RESET_WINDOW_MS = 60_000L;

    public RateLimitFilter() {
        super(Config.class);
    }

    @Override
    public GatewayFilter apply(Config config) {
        return (exchange, chain) -> {
            String clientIp = exchange.getRequest().getRemoteAddress() != null
                ? exchange.getRequest().getRemoteAddress().getAddress().getHostAddress()
                : "unknown";

            long now = System.currentTimeMillis();
            lastResetTime.compute(clientIp, (k, lastReset) -> {
                if (lastReset == null || now - lastReset > RESET_WINDOW_MS) {
                    requestCounts.put(clientIp, new AtomicInteger(0));
                    return now;
                }
                return lastReset;
            });

            int count = requestCounts.computeIfAbsent(clientIp, k -> new AtomicInteger(0)).incrementAndGet();

            if (count > config.getMaxRequests()) {
                log.warn("Rate limit exceeded for {}: {}/{}", clientIp, count, config.getMaxRequests());
                exchange.getResponse().setStatusCode(HttpStatus.TOO_MANY_REQUESTS);
                return exchange.getResponse().setComplete();
            }

            exchange.getResponse().getHeaders().add("X-RateLimit-Remaining",
                String.valueOf(config.getMaxRequests() - count));

            return chain.filter(exchange);
        };
    }

    public static class Config {
        private int maxRequests = 100;

        public int getMaxRequests() { return maxRequests; }
        public void setMaxRequests(int maxRequests) { this.maxRequests = maxRequests; }
    }
}
