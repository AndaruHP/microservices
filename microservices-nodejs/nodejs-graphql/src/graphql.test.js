const request = require("supertest");
const express = require("express");
const { ApolloServer } = require("apollo-server-express");
const { typeDefs } = require("../src/schema");
const { resolvers, createLoaders } = require("../src/resolvers");
const { initModels, getBooks, addBook, removeBook, getAuthors, getBookById } = require("../src/models");

describe("GraphQL Service", () => {
  let app;
  let server;

  beforeEach(async () => {
    initModels();
    app = express();

    server = new ApolloServer({
      typeDefs,
      resolvers,
      context: () => ({ loaders: createLoaders() }),
    });

    await server.start();
    server.applyMiddleware({ app, path: "/graphql" });
  });

  afterEach(async () => {
    if (server) {
      await server.stop();
    }
  });

  test("should fetch all books", async () => {
    const books = getBooks();
    expect(books.length).toBeGreaterThan(0);
  });

  test("should fetch single book", () => {
    const book = getBookById("1");
    expect(book).toBeTruthy();
    expect(book.title).toBe("Design Patterns");
  });

  test("should fetch all authors", () => {
    const authors = getAuthors();
    expect(authors.length).toBeGreaterThan(0);
  });

  test("should create a book", () => {
    const book = addBook({ title: "Test Book", isbn: "123", authorId: 1 });
    expect(book.title).toBe("Test Book");
    expect(book.id).toBeTruthy();
  });

  test("should delete a book", () => {
    const result = removeBook("1");
    expect(result).toBe(true);
  });

  test("should return false for non-existent book deletion", () => {
    const result = removeBook("999");
    expect(result).toBe(false);
  });

  test("graphql endpoint should work", async () => {
    const query = { query: "{ books { id title } }" };
    const res = await request(app).post("/graphql").send(query);
    expect(res.statusCode).toBe(200);
    expect(res.body.data.books.length).toBeGreaterThan(0);
  });
});
