package com.example.gateway.handler;

import lombok.extern.slf4j.Slf4j;
import org.springframework.boot.web.reactive.error.ErrorWebExceptionHandler;
import org.springframework.core.annotation.Order;
import org.springframework.http.HttpStatus;
import org.springframework.http.MediaType;
import org.springframework.stereotype.Component;
import org.springframework.web.server.ServerWebExchange;
import reactor.core.publisher.Mono;

@Component
@Order(-1)
@Slf4j
public class ErrorHandler implements ErrorWebExceptionHandler {

    @Override
    public Mono<Void> handle(ServerWebExchange exchange, Throwable ex) {
        String message = ex.getMessage() != null ? ex.getMessage() : "";
        log.error("Gateway error: {}", message);

        HttpStatus status = switch (message) {
            case String msg when msg.contains("Connection refused") -> HttpStatus.SERVICE_UNAVAILABLE;
            case String msg when msg.contains("Timeout") -> HttpStatus.GATEWAY_TIMEOUT;
            case String msg when msg.contains("404") -> HttpStatus.NOT_FOUND;
            default -> HttpStatus.INTERNAL_SERVER_ERROR;
        };

        exchange.getResponse().setStatusCode(status);
        exchange.getResponse().getHeaders().setContentType(MediaType.APPLICATION_JSON);

        String body = """
            {"error":"%s","message":"%s","status":%d}
            """.formatted(status.getReasonPhrase(), message, status.value());

        return exchange.getResponse().writeWith(
            Mono.just(exchange.getResponse().bufferFactory().wrap(body.getBytes()))
        );
    }
}
