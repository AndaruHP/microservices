package com.example.gateway.config;

import com.example.gateway.filter.RateLimitFilter;
import lombok.extern.slf4j.Slf4j;
import org.springframework.cloud.gateway.route.RouteLocator;
import org.springframework.cloud.gateway.route.builder.RouteLocatorBuilder;
import org.springframework.context.annotation.Bean;
import org.springframework.context.annotation.Configuration;

@Configuration
@Slf4j
public class GatewayConfig {

    @Bean
    public RouteLocator routes(RouteLocatorBuilder builder) {
        return builder.routes()
            .route("order-service", r -> r
                .path("/api/orders/**")
                .filters(f -> f
                    .stripPrefix(2)
                    .addRequestHeader("X-Gateway-Source", "api-gateway")
                    .addResponseHeader("X-Gateway-Version", "1.0")
                    .circuitBreaker(c -> c
                        .setName("orderCircuitBreaker")
                        .setFallbackUri("forward:/fallback/orders"))
                    .retry(1)
                    .filter(new RateLimitFilter().apply(new RateLimitFilter.Config()))
                )
                .uri("http://localhost:8081"))
            .route("user-service", r -> r
                .path("/api/users/**")
                .filters(f -> f
                    .stripPrefix(2)
                    .addRequestHeader("X-Gateway-Source", "api-gateway")
                )
                .uri("http://localhost:8082"))
            .route("product-service", r -> r
                .path("/api/products/**")
                .filters(f -> f
                    .stripPrefix(2)
                    .modifyRequestBody(String.class, String.class,
                        (exchange, body) -> {
                            exchange.getRequest().getHeaders().forEach((name, values) ->
                                log.debug("{}: {}", name, values));
                            return reactor.core.publisher.Mono.just("[gateway] " + body);
                        })
                )
                .uri("http://localhost:8083"))
            .build();
    }
}
