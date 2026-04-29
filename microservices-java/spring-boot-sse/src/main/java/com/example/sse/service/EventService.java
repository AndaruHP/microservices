package com.example.sse.service;

import com.example.sse.model.Event;
import lombok.extern.slf4j.Slf4j;
import org.springframework.stereotype.Service;
import reactor.core.publisher.Flux;
import reactor.core.publisher.Sinks;
import reactor.core.Disposable;

import jakarta.annotation.PreDestroy;

import java.time.Duration;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.CopyOnWriteArrayList;
import java.util.concurrent.atomic.AtomicInteger;

@Service
@Slf4j
public class EventService {

    private final Sinks.Many<Event> eventSink = Sinks.many().multicast().onBackpressureBuffer(100);
    private final CopyOnWriteArrayList<Event> eventHistory = new CopyOnWriteArrayList<>();
    private final AtomicInteger counter = new AtomicInteger(0);
    private Disposable eventGenerationSubscription;

    private static final List<String> PRICE_SYMBOLS = List.of("BTC", "ETH", "AAPL", "GOOGL", "MSFT");
    private static final List<String> ORDER_STATUSES = List.of("PENDING", "PROCESSING", "SHIPPED", "DELIVERED");

    public Flux<Event> streamEvents() {
        return eventSink.asFlux();
    }

    public Flux<Event> streamEventsByType(String type) {
        return eventSink.asFlux()
            .filter(event -> event.type().equalsIgnoreCase(type));
    }

    public List<Event> getHistory() {
        return List.copyOf(eventHistory);
    }

    public int count() {
        return eventHistory.size();
    }

    public void startGeneratingEvents() {
        eventGenerationSubscription = Flux.interval(Duration.ofSeconds(1))
            .map(this::generateEvent)
            .doOnNext(event -> {
                var result = eventSink.tryEmitNext(event);
                if (result.equals(Sinks.EmitResult.FAIL_OVERFLOW)) {
                    log.warn("Event dropped: buffer full");
                }
                eventHistory.add(event);
                if (eventHistory.size() > 1000) {
                    eventHistory.remove(0);
                }
            })
            .doOnError(e -> log.error("Event generation error", e))
            .retry()
            .subscribe();
    }

    @PreDestroy
    public void stopGeneratingEvents() {
        if (eventGenerationSubscription != null && !eventGenerationSubscription.isDisposed()) {
            eventGenerationSubscription.dispose();
        }
    }

    private Event generateEvent(long sequence) {
        Event.Type[] types = Event.Type.values();
        Event.Type type = types[(int) (sequence % types.length)];
        String data = switch (type) {
            case PRICE_UPDATE -> String.format("{\"symbol\":\"%s\",\"price\":%.2f}",
                PRICE_SYMBOLS.get((int) (sequence % PRICE_SYMBOLS.size())), 100 + Math.random() * 900);
            case ORDER_STATUS -> String.format("{\"orderId\":\"ORD-%d\",\"status\":\"%s\"}",
                counter.incrementAndGet(), ORDER_STATUSES.get((int) (sequence % ORDER_STATUSES.size())));
            case SYSTEM_ALERT -> String.format("{\"level\":\"INFO\",\"message\":\"System check #%d\"}", counter.incrementAndGet());
            case USER_ACTIVITY -> String.format("{\"action\":\"login\",\"userId\":\"USR-%d\"}", counter.incrementAndGet());
        };
        return new Event(
            UUID.randomUUID().toString(),
            type.name(),
            data,
            java.time.Instant.now()
        );
    }
}
