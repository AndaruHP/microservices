package com.example.sse.controller;

import com.example.sse.model.Event;
import com.example.sse.service.EventService;
import lombok.RequiredArgsConstructor;
import lombok.extern.slf4j.Slf4j;
import org.springframework.http.MediaType;
import org.springframework.web.bind.annotation.*;
import reactor.core.publisher.Flux;

@RestController
@RequestMapping("/stream")
@RequiredArgsConstructor
@Slf4j
public class EventController {

    private final EventService eventService;

    @GetMapping(value = "/events", produces = MediaType.TEXT_EVENT_STREAM_VALUE)
    public Flux<Event> streamAllEvents() {
        log.info("New SSE connection: all events");
        return eventService.streamEvents()
            .doOnCancel(() -> log.info("SSE connection closed: all events"))
            .doOnError(e -> log.error("SSE error", e));
    }

    @GetMapping(value = "/events/{type}", produces = MediaType.TEXT_EVENT_STREAM_VALUE)
    public Flux<Event> streamEventsByType(@PathVariable String type) {
        log.info("New SSE connection: type={}", type);
        try {
            Event.Type.valueOf(type.toUpperCase());
        } catch (IllegalArgumentException e) {
            return Flux.error(new IllegalArgumentException("Invalid type"));
        }
        return eventService.streamEventsByType(type)
            .doOnCancel(() -> log.info("SSE connection closed: type={}", type))
            .doOnError(e -> log.error("SSE error for type={}", type, e));
    }
}
