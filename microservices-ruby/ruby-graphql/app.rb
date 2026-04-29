require "sinatra"
require "json"
require_relative "schema"

set :port, 8084
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"
set :logging, true

configure :development do
  register Sinatra::Reloader
end

before do
  content_type :json
  logger.info "#{request.request_method} #{request.path_info}"
end

post "/graphql" do
  query = JSON.parse(request.body.read)
  result = BookSchema.execute(
    query["query"],
    variables: query["variables"] || {},
    context: {},
  )
  body result.to_json
rescue => e
  logger.error "GraphQL error: #{e.message}"
  status 500
  { errors: [{ message: e.message }] }.to_json
end

get "/" do
  {
    service: "ruby-graphql",
    version: "1.0.0",
    endpoint: "POST /graphql",
    docs: "https://graphql.org/learn/",
  }.to_json
end
