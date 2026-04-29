package com.example.graphql.model;

public record Book(
    String id,
    String title,
    String isbn,
    String authorId
) {}
