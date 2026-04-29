require "graphql"

module Resolvers
  BookStore = {
    books: {
      "1" => { id: "1", title: "Design Patterns", isbn: "978-0135974445", authorId: "1" },
      "2" => { id: "2", title: "Clean Code", isbn: "978-0132350884", authorId: "2" },
      "3" => { id: "3", title: "The Pragmatic Programmer", isbn: "978-0135957871", authorId: "3" },
    },
    authors: {
      "1" => { id: "1", name: "Gang of Four", bio: "Erich Gamma, Richard Helm, Ralph Johnson, John Vlissides" },
      "2" => { id: "2", name: "Robert C. Martin", bio: "Software engineer and author" },
      "3" => { id: "3", name: "David Thomas", bio: "Programmer and author" },
    },
    next_book_id: 4,
  }.freeze

  class BooksResolver
    def self.call(_obj, _args, _ctx)
      BookStore[:books].values
    end
  end

  class BookResolver
    def self.call(_obj, args, _ctx)
      id = args[:id]
      BookStore[:books][id] or raise GraphQL::ExecutionError, "Book not found: #{id}"
    end
  end

  class AuthorsResolver
    def self.call(_obj, _args, _ctx)
      BookStore[:authors].values
    end
  end

  class CreateBookResolver
    def self.call(_obj, args, _ctx)
      id = BookStore[:next_book_id].to_s
      BookStore[:next_book_id] += 1
      book = {
        id: id,
        title: args[:title],
        isbn: args[:isbn],
        authorId: args[:authorId],
      }
      unless BookStore[:authors].key?(args[:authorId])
        raise GraphQL::ExecutionError, "Author not found: #{args[:authorId]}"
      end
      BookStore[:books][id] = book
      book
    end
  end

  class DeleteBookResolver
    def self.call(_obj, args, _ctx)
      id = args[:id]
      book = BookStore[:books].delete(id)
      book or raise GraphQL::ExecutionError, "Book not found: #{id}"
      book
    end
  end

  class AuthorLoader
    def self.load(author_id)
      BookStore[:authors][author_id]
    end
  end
end
