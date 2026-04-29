package com.example.sse;

import com.example.sse.service.EventService;
import org.springframework.boot.CommandLineRunner;
import org.springframework.boot.SpringApplication;
import org.springframework.boot.autoconfigure.SpringBootApplication;
import org.springframework.context.annotation.Bean;

@SpringBootApplication
public class SseApplication {

    public static void main(String[] args) {
        SpringApplication.run(SseApplication.class, args);
    }

    @Bean
    public CommandLineRunner startEventGeneration(EventService eventService) {
        return args -> eventService.startGeneratingEvents();
    }
}
