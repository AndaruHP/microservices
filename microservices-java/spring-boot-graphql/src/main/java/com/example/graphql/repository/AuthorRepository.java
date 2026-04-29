package com.example.graphql.repository;

import com.example.graphql.model.Author;
import org.springframework.stereotype.Repository;

import java.util.*;
import java.util.concurrent.ConcurrentHashMap;

@Repository
public class AuthorRepository {
    private final ConcurrentHashMap<String, Author> authors = new ConcurrentHashMap<>();

    {
        authors.put("1", new Author("1", "Joshua Bloch"));
        authors.put("2", new Author("2", "Martin Fowler"));
        authors.put("3", new Author("3", "Robert C. Martin"));
    }

    public Optional<Author> findById(String id) {
        return Optional.ofNullable(authors.get(id));
    }

    public List<Author> findAll() {
        return new ArrayList<>(authors.values());
    }
}
