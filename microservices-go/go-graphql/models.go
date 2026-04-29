package main

import (
	"context"
	"fmt"
	"log/slog"
	"sync"
)

type Book struct {
	ID     string  `json:"id"`
	Title  string  `json:"title"`
	ISBN   string  `json:"isbn"`
	Author Author  `json:"author"`
}

type Author struct {
	ID   string `json:"id"`
	Name string `json:"name"`
}

type Store struct {
	mu      sync.RWMutex
	books   []*Book
	authors []*Author
	nextID  int
}

func NewStore() *Store {
	s := &Store{
		books:   make([]*Book, 0),
		authors: make([]*Author, 0),
		nextID:  1,
	}
	s.seed()
	return s
}

func (s *Store) seed() {
	s.authors = []*Author{
		{ID: "1", Name: "George Orwell"},
		{ID: "2", Name: "Aldous Huxley"},
		{ID: "3", Name: "Ray Bradbury"},
	}
	s.books = []*Book{
		{ID: "1", Title: "1984", ISBN: "978-0451524935", Author: *s.authors[0]},
		{ID: "2", Title: "Brave New World", ISBN: "978-0060850524", Author: *s.authors[1]},
		{ID: "3", Title: "Fahrenheit 451", ISBN: "978-1451673314", Author: *s.authors[2]},
	}
	s.nextID = 4
}

func (s *Store) GetBooks() []*Book {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.books
}

func (s *Store) GetBook(id string) *Book {
	s.mu.RLock()
	defer s.mu.RUnlock()
	for _, b := range s.books {
		if b.ID == id {
			return b
		}
	}
	return nil
}

func (s *Store) GetAuthors() []*Author {
	s.mu.RLock()
	defer s.mu.RUnlock()
	return s.authors
}

func (s *Store) CreateBook(title, isbn, authorID string) (*Book, error) {
	s.mu.Lock()
	defer s.mu.Unlock()

	var foundAuthor *Author
	for _, a := range s.authors {
		if a.ID == authorID {
			foundAuthor = a
			break
		}
	}
	if foundAuthor == nil {
		return nil, fmt.Errorf("author not found: %s", authorID)
	}

	book := &Book{
		ID:     fmt.Sprintf("%d", s.nextID),
		Title:  title,
		ISBN:   isbn,
		Author: *foundAuthor,
	}
	s.nextID++
	s.books = append(s.books, book)
	slog.Info("created book", "id", book.ID, "title", book.Title)
	return book, nil
}

func (s *Store) DeleteBook(id string) (bool, error) {
	s.mu.Lock()
	defer s.mu.Unlock()

	for i, b := range s.books {
		if b.ID == id {
			s.books = append(s.books[:i], s.books[i+1:]...)
			slog.Info("deleted book", "id", id)
			return true, nil
		}
	}
	return false, fmt.Errorf("book not found: %s", id)
}

func (s *Store) LoadAuthor(ctx context.Context, authorID string) (*Author, error) {
	s.mu.RLock()
	defer s.mu.RUnlock()
	for _, a := range s.authors {
		if a.ID == authorID {
			return a, nil
		}
	}
	return nil, fmt.Errorf("author not found: %s", authorID)
}
