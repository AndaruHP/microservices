const { getBooks, getAuthors, getBookById, getAuthorById, addBook, removeBook } = require("./models");
const DataLoader = require("dataloader");

function createLoaders() {
  return {
    authorLoader: new DataLoader(async (authorIds) => {
      console.log(`DataLoader: batch loading authors for IDs: ${authorIds.join(", ")}`);
      return authorIds.map((id) => getAuthorById(id));
    }),
  };
}

const resolvers = {
  Query: {
    books: async () => {
      console.log("Query: fetching all books");
      return getBooks();
    },
    book: async (_, { id }) => {
      console.log(`Query: fetching book with id ${id}`);
      return getBookById(id);
    },
    authors: async () => {
      console.log("Query: fetching all authors");
      return getAuthors();
    },
  },
  Book: {
    author: async (book, _, context) => {
      console.log(`Resolving author for book "${book.title}" (authorId: ${book.authorId})`);
      return context.loaders.authorLoader.load(book.authorId);
    },
  },
  Mutation: {
    createBook: async (_, { title, isbn, authorId }) => {
      console.log(`Mutation: creating book "${title}"`);
      return addBook({ title, isbn, authorId });
    },
    deleteBook: async (_, { id }) => {
      console.log(`Mutation: deleting book with id ${id}`);
      return removeBook(id);
    },
  },
};

module.exports = { resolvers, createLoaders };
