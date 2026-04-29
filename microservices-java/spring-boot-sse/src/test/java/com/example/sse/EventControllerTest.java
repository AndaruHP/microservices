package com.example.sse;

import com.example.sse.model.Event;
import com.example.sse.service.EventService;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.web.reactive.WebFluxTest;
import org.springframework.boot.test.mock.mockito.MockBean;
import org.springframework.http.MediaType;
import org.springframework.test.web.reactive.server.WebTestClient;
import reactor.core.publisher.Flux;
import reactor.test.StepVerifier;

import java.time.Duration;
import java.time.Instant;
import java.util.List;

import static org.mockito.Mockito.when;

@WebFluxTest
class EventControllerTest {

    @Autowired
    private WebTestClient webTestClient;

    @MockBean
    private EventService eventService;

    @Test
    void streamAllEvents_shouldEmitEvents() {
        List<Event> events = List.of(
            new Event("1", "PRICE_UPDATE", "{\"symbol\":\"BTC\",\"price\":500.00}", Instant.now()),
            new Event("2", "ORDER_STATUS", "{\"orderId\":\"ORD-1\",\"status\":\"PENDING\"}", Instant.now()),
            new Event("3", "SYSTEM_ALERT", "{\"level\":\"INFO\",\"message\":\"check\"}", Instant.now())
        );

        when(eventService.streamEvents()).thenReturn(Flux.fromIterable(events));

        webTestClient.get().uri("/stream/events")
            .accept(MediaType.TEXT_EVENT_STREAM)
            .exchange()
            .expectStatus().isOk()
            .expectHeader().contentTypeCompatibleWith(MediaType.TEXT_EVENT_STREAM)
            .expectBodyList(Event.class)
            .value(list -> org.junit.jupiter.api.Assertions.assertEquals(3, list.size()));
    }

    @Test
    void streamEventsByType_shouldFilterByType() {
        List<Event> events = List.of(
            new Event("1", "PRICE_UPDATE", "{\"symbol\":\"BTC\",\"price\":500.00}", Instant.now()),
            new Event("2", "PRICE_UPDATE", "{\"symbol\":\"ETH\",\"price\":300.00}", Instant.now())
        );

        when(eventService.streamEventsByType("PRICE_UPDATE")).thenReturn(Flux.fromIterable(events));

        webTestClient.get().uri("/stream/events/PRICE_UPDATE")
            .accept(MediaType.TEXT_EVENT_STREAM)
            .exchange()
            .expectStatus().isOk()
            .expectHeader().contentTypeCompatibleWith(MediaType.TEXT_EVENT_STREAM)
            .expectBodyList(Event.class)
            .value(list -> {
                org.junit.jupiter.api.Assertions.assertEquals(2, list.size());
                list.forEach(event -> org.junit.jupiter.api.Assertions.assertEquals("PRICE_UPDATE", event.type()));
            });
    }

    @Test
    void getEvents_shouldReturnHistory() {
        List<Event> events = List.of(
            new Event("1", "PRICE_UPDATE", "{\"symbol\":\"BTC\",\"price\":500.00}", Instant.now()),
            new Event("2", "ORDER_STATUS", "{\"orderId\":\"ORD-1\",\"status\":\"PENDING\"}", Instant.now())
        );

        when(eventService.getHistory()).thenReturn(events);

        webTestClient.get().uri("/events")
            .exchange()
            .expectStatus().isOk()
            .expectBodyList(Event.class)
            .value(list -> org.junit.jupiter.api.Assertions.assertEquals(2, list.size()));
    }

    @Test
    void getEventCount_shouldReturnCount() {
        when(eventService.count()).thenReturn(3);

        webTestClient.get().uri("/events/count")
            .exchange()
            .expectStatus().isOk()
            .expectBody(Integer.class)
            .isEqualTo(3);
    }

    @Test
    void eventService_streamEventsByType_shouldFilterCorrectly() {
        EventService service = new EventService();
        service.startGeneratingEvents();

        StepVerifier.create(service.streamEventsByType("PRICE_UPDATE").take(2))
            .expectNextMatches(event -> "PRICE_UPDATE".equals(event.type()))
            .expectNextMatches(event -> "PRICE_UPDATE".equals(event.type()))
            .thenCancel()
            .verify(Duration.ofSeconds(10));
    }
}
