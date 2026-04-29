const { gql } = require("apollo-server-express");

const typeDefs = gql`
  type Author {
    id: ID!
    name: String!
    bio: String
  }

  type Book {
    id: ID!
    title: String!
    isbn: String!
    authorId: Int!
    author: Author
  }

  type Query {
    books: [Book!]!
    book(id: ID!): Book
    authors: [Author!]!
  }

  type Mutation {
    createBook(title: String!, isbn: String!, authorId: Int!): Book!
    deleteBook(id: ID!): Boolean!
  }
`;

module.exports = { typeDefs };
