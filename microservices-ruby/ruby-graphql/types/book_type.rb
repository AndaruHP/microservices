require "graphql"
require_relative "author_type"

BookType = GraphQL::ObjectType.define do
  name "Book"
  description "A book in the catalog"

  field :id, !types.ID, "Unique identifier"
  field :title, !types.String, "Book title"
  field :isbn, types.String, "ISBN number"
  field :authorId, types.ID, "Author reference"
  field :author, AuthorType, "The author of this book" do
    resolve ->(obj, args, ctx) {
      Resolvers::AuthorLoader.load(obj[:authorId])
    }
  end
end
