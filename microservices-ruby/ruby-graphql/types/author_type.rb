require "graphql"
require_relative "book_type"

AuthorType = GraphQL::ObjectType.define do
  name "Author"
  description "A book author"

  field :id, !types.ID, "Unique identifier"
  field :name, !types.String, "Author name"
  field :bio, types.String, "Author biography"
  field :books, types[BookType], "Books written by this author" do
    resolve ->(obj, args, ctx) {
      Resolvers::BookStore[:books].values.select { |b| b[:authorId] == obj[:id] }
    }
  end
end
