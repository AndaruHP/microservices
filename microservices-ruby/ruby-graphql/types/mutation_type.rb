require "graphql"
require_relative "book_type"
require_relative "../resolvers"

MutationType = GraphQL::ObjectType.define do
  name "Mutation"
  description "The mutation root of this schema"

  field :createBook do
    type BookType
    description "Create a new book"
    argument :title, !types.String
    argument :isbn, types.String
    argument :authorId, !types.ID

    resolve Resolvers::CreateBookResolver
  end

  field :deleteBook do
    type BookType
    description "Delete a book by ID"
    argument :id, !types.ID

    resolve Resolvers::DeleteBookResolver
  end
end
