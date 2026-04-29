package com.example.graphql.controller;

import com.example.graphql.model.Book;
import org.springframework.graphql.data.method.annotation.SubscriptionMapping;
import org.springframework.stereotype.Controller;
import reactor.core.publisher.Flux;
import reactor.core.publisher.Sinks;

@Controller
public class BookSubscriptionController {

    private final Sinks.Many<Book> bookSink = Sinks.many().multicast().onBackpressureBuffer();

    @SubscriptionMapping
    public Flux<Book> bookCreated() {
        return bookSink.asFlux();
    }

    public void publishBook(Book book) {
        bookSink.tryEmitNext(book);
    }
}
