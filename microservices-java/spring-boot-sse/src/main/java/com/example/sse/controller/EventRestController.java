package com.example.sse.controller;

import com.example.sse.model.Event;
import com.example.sse.service.EventService;
import lombok.RequiredArgsConstructor;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;

@RestController
@RequestMapping("/events")
@RequiredArgsConstructor
public class EventRestController {

    private final EventService eventService;

    @GetMapping
    public ResponseEntity<List<Event>> getEvents() {
        return ResponseEntity.ok(eventService.getHistory());
    }

    @GetMapping("/count")
    public ResponseEntity<Integer> getEventCount() {
        return ResponseEntity.ok(eventService.count());
    }
}
