package com.example.tracing.interceptor;

import io.opentelemetry.api.OpenTelemetry;
import io.opentelemetry.api.trace.Span;
import io.opentelemetry.api.trace.SpanKind;
import io.opentelemetry.api.trace.Tracer;
import io.opentelemetry.context.Scope;
import jakarta.annotation.PostConstruct;
import lombok.extern.slf4j.Slf4j;
import org.springframework.http.HttpRequest;
import org.springframework.http.client.ClientHttpRequestExecution;
import org.springframework.http.client.ClientHttpRequestInterceptor;
import org.springframework.http.client.ClientHttpResponse;
import org.springframework.stereotype.Component;

import java.io.IOException;

@Component
@Slf4j
public class TracingInterceptor implements ClientHttpRequestInterceptor {

    private final OpenTelemetry openTelemetry;
    private Tracer tracer;

    public TracingInterceptor(OpenTelemetry openTelemetry) {
        this.openTelemetry = openTelemetry;
    }

    @PostConstruct
    public void init() {
        tracer = openTelemetry.getTracer("http-client", "1.0.0");
    }

    @Override
    public ClientHttpResponse intercept(HttpRequest request, byte[] body,
                                         ClientHttpRequestExecution execution) throws IOException {
        Span span = tracer.spanBuilder("HTTP " + request.getMethod().name() + " " + request.getURI().getPath())
            .setSpanKind(SpanKind.CLIENT)
            .startSpan();

        try (Scope scope = span.makeCurrent()) {
            span.setAttribute("http.method", request.getMethod().name());
            span.setAttribute("http.url", request.getURI().toString());

            ClientHttpResponse response = execution.execute(request, body);

            span.setAttribute("http.status_code", response.getRawStatusCode());
            span.setStatus(io.opentelemetry.api.trace.StatusCode.OK);

            log.info("Outgoing request: {} {} - {}",
                request.getMethod(), request.getURI(), response.getRawStatusCode());

            return response;
        } catch (Exception e) {
            span.recordException(e);
            span.setStatus(io.opentelemetry.api.trace.StatusCode.ERROR, e.getMessage());
            throw e;
        } finally {
            span.end();
        }
    }
}
