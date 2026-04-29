require "graphql"
require_relative "types/query_type"
require_relative "types/mutation_type"

class BookSchema < GraphQL::Schema
  query QueryType
  mutation MutationType

  rescue_from(StandardError) do |err, obj, args, ctx, field|
    puts "[GraphQL Error] #{err.message}"
    { message: err.message }
  end
end
