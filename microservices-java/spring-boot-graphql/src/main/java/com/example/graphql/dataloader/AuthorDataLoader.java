package com.example.graphql.dataloader;

import com.example.graphql.model.Author;
import com.example.graphql.model.Book;
import com.example.graphql.repository.AuthorRepository;
import org.springframework.graphql.data.method.annotation.BatchMapping;
import org.springframework.stereotype.Controller;

import java.util.List;

@Controller
public class AuthorDataLoader {

    private final AuthorRepository authorRepository;

    public AuthorDataLoader(AuthorRepository authorRepository) {
        this.authorRepository = authorRepository;
    }

    @BatchMapping(typeName = "Book", field = "author")
    public List<Author> authors(List<Book> books) {
        return books.stream()
            .map(book -> authorRepository.findById(book.authorId()).orElse(null))
            .toList();
    }
}
