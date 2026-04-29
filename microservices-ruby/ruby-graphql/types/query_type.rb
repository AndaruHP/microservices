require "graphql"
require_relative "book_type"
require_relative "author_type"
require_relative "../resolvers"

QueryType = GraphQL::ObjectType.define do
  name "Query"
  description "The query root of this schema"

  field :books do
    type types[BookType]
    description "Get all books"
    resolve Resolvers::BooksResolver
  end

  field :book do
    type BookType
    description "Get a book by ID"
    argument :id, !types.ID

    resolve Resolvers::BookResolver
  end

  field :authors do
    type types[AuthorType]
    description "Get all authors"
    resolve Resolvers::AuthorsResolver
  end
end
