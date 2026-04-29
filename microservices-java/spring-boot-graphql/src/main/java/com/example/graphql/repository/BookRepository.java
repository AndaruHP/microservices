package com.example.graphql.repository;

import com.example.graphql.model.Book;
import org.springframework.stereotype.Repository;

import java.util.*;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.atomic.AtomicInteger;

@Repository
public class BookRepository {
    private final ConcurrentHashMap<String, Book> books = new ConcurrentHashMap<>();
    private final AtomicInteger idCounter = new AtomicInteger(1);

    {
        books.put("1", new Book("1", "Effective Java", "978-0134685991", "1"));
        books.put("2", new Book("2", "Design Patterns", "978-0201633610", "2"));
        books.put("3", new Book("3", "Clean Code", "978-0132350884", "3"));
        idCounter.set(4);
    }

    public Book save(Book book) {
        String id = String.valueOf(idCounter.getAndIncrement());
        Book withId = new Book(id, book.title(), book.isbn(), book.authorId());
        books.put(id, withId);
        return withId;
    }

    public Optional<Book> findById(String id) {
        return Optional.ofNullable(books.get(id));
    }

    public List<Book> findAll() {
        return new ArrayList<>(books.values());
    }

    public boolean deleteById(String id) {
        return books.remove(id) != null;
    }

    public List<Book> findByAuthorId(String authorId) {
        return books.values().stream()
            .filter(b -> b.authorId().equals(authorId))
            .toList();
    }
}
