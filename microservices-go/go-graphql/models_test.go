package main

import (
	"testing"
)

func TestStoreSeed(t *testing.T) {
	store := NewStore()
	books := store.GetBooks()
	if len(books) != 3 {
		t.Errorf("expected 3 books, got %d", len(books))
	}
	authors := store.GetAuthors()
	if len(authors) != 3 {
		t.Errorf("expected 3 authors, got %d", len(authors))
	}
}

func TestGetBook(t *testing.T) {
	store := NewStore()
	book := store.GetBook("1")
	if book == nil {
		t.Fatal("expected book, got nil")
	}
	if book.Title != "1984" {
		t.Errorf("expected title '1984', got '%s'", book.Title)
	}
}

func TestGetBookNotFound(t *testing.T) {
	store := NewStore()
	book := store.GetBook("999")
	if book != nil {
		t.Error("expected nil for non-existent book")
	}
}

func TestCreateBook(t *testing.T) {
	store := NewStore()
	book, err := store.CreateBook("Dune", "978-0441172719", "1")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if book.Title != "Dune" {
		t.Errorf("expected 'Dune', got '%s'", book.Title)
	}
	if book.Author.Name != "George Orwell" {
		t.Errorf("expected author 'George Orwell', got '%s'", book.Author.Name)
	}
}

func TestCreateBookInvalidAuthor(t *testing.T) {
	store := NewStore()
	_, err := store.CreateBook("Dune", "978-0441172719", "999")
	if err == nil {
		t.Error("expected error for invalid author")
	}
}

func TestDeleteBook(t *testing.T) {
	store := NewStore()
	initial := len(store.GetBooks())
	ok, err := store.DeleteBook("1")
	if err != nil {
		t.Fatalf("unexpected error: %v", err)
	}
	if !ok {
		t.Error("expected true")
	}
	if len(store.GetBooks()) != initial-1 {
		t.Errorf("expected %d books, got %d", initial-1, len(store.GetBooks()))
	}
}

func TestDeleteBookNotFound(t *testing.T) {
	store := NewStore()
	_, err := store.DeleteBook("999")
	if err == nil {
		t.Error("expected error for non-existent book")
	}
}

func TestBuildSchema(t *testing.T) {
	store := NewStore()
	schema, err := BuildSchema(store)
	if err != nil {
		t.Fatalf("failed to build schema: %v", err)
	}
	if schema.QueryType() == nil {
		t.Error("expected query type")
	}
	if schema.MutationType() == nil {
		t.Error("expected mutation type")
	}
}
