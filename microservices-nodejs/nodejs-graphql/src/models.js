let books = [
  { id: "1", title: "Design Patterns", isbn: "978-0135974445", authorId: 1 },
  { id: "2", title: "Clean Code", isbn: "978-0132350884", authorId: 2 },
  { id: "3", title: "The Pragmatic Programmer", isbn: "978-0135957059", authorId: 3 },
  { id: "4", title: "Refactoring", isbn: "978-0134474572", authorId: 2 },
];

let authors = [
  { id: 1, name: "Erich Gamma", bio: "Co-author of Design Patterns" },
  { id: 2, name: "Robert C. Martin", bio: "Uncle Bob, software craftsmanship advocate" },
  { id: 3, name: "David Thomas", bio: "Co-author of The Pragmatic Programmer" },
];

let nextBookId = 5;

function initModels() {
  console.log("Models initialized with in-memory data");
}

function getBooks() {
  return books;
}

function getBookById(id) {
  return books.find((b) => b.id === id) || null;
}

function getAuthors() {
  return authors;
}

function getAuthorById(id) {
  return authors.find((a) => a.id === id) || null;
}

function addBook({ title, isbn, authorId }) {
  const book = { id: String(nextBookId++), title, isbn, authorId };
  books.push(book);
  console.log(`Book added: ${book.title} (id: ${book.id})`);
  return book;
}

function removeBook(id) {
  const index = books.findIndex((b) => b.id === id);
  if (index === -1) {
    console.log(`Book with id ${id} not found`);
    return false;
  }
  const removed = books.splice(index, 1);
  console.log(`Book removed: ${removed[0].title}`);
  return true;
}

module.exports = {
  initModels,
  getBooks,
  getBookById,
  getAuthors,
  getAuthorById,
  addBook,
  removeBook,
};
