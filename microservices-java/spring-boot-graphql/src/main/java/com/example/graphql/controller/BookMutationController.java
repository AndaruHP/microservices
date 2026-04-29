package com.example.graphql.controller;

import com.example.graphql.model.Book;
import com.example.graphql.repository.AuthorRepository;
import com.example.graphql.repository.BookRepository;
import org.springframework.graphql.data.method.annotation.Argument;
import org.springframework.graphql.data.method.annotation.MutationMapping;
import org.springframework.stereotype.Controller;

@Controller
public class BookMutationController {

    private final BookRepository bookRepository;
    private final AuthorRepository authorRepository;
    private final BookSubscriptionController subscriptionController;

    public BookMutationController(BookRepository bookRepository, AuthorRepository authorRepository, BookSubscriptionController subscriptionController) {
        this.bookRepository = bookRepository;
        this.authorRepository = authorRepository;
        this.subscriptionController = subscriptionController;
    }

    @MutationMapping
    public Book createBook(@Argument String title, @Argument String isbn, @Argument String authorId) {
        if (authorRepository.findById(authorId).isEmpty()) {
            throw new IllegalArgumentException("Author not found with id: " + authorId);
        }
        Book book = new Book(null, title, isbn, authorId);
        Book savedBook = bookRepository.save(book);
        subscriptionController.publishBook(savedBook);
        return savedBook;
    }

    @MutationMapping
    public Boolean deleteBook(@Argument String id) {
        if (bookRepository.findById(id).isEmpty()) {
            throw new IllegalArgumentException("Book not found with id: " + id);
        }
        return bookRepository.deleteById(id);
    }
}
