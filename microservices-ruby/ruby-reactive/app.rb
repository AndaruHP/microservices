require "sinatra"
require "json"
require "async"
require_relative "database"
require_relative "models"
require_relative "repository"
require_relative "user_service"
require_relative "user_handler"

set :port, 8090
set :bind, "0.0.0.0"
set :json_content_type, :json

database = Database.new
repository = UserRepository.new(database)
user_service = UserService.new(repository)
user_handler = UserHandler.new(user_service)

begin
  database.setup
rescue => e
  puts "[App] Database setup failed: #{e.message}"
  puts "[App] Ensure PostgreSQL is running via docker-compose"
end

before do
  content_type :json
  puts "[#{Time.now.iso8601}] #{request.request_method} #{request.path_info}"
end

not_found do
  status 404
  { error: "Not Found", message: "The requested resource was not found" }.to_json
end

error do
  status 500
  { error: "Internal Server Error", message: env["sinatra.error"].message }.to_json
end

post "/users" do
  data = JSON.parse(request.body.read)
  name = data["name"]
  email = data["email"]
  age = data["age"]

  raise "Missing name" if name.nil?
  raise "Missing email" if email.nil?
  raise "Missing age" if age.nil?

  user = user_handler.async_create(name, email, age).wait
  status 201
  user.to_h.to_json
rescue => e
  status 400
  { error: e.message }.to_json
end

get "/users" do
  users = user_service.find_all
  users.map(&:to_h).to_json
end

put "/users/:id" do
  data = JSON.parse(request.body.read)
  id = params[:id]
  name = data["name"]
  email = data["email"]
  age = data["age"]

  user = user_service.update(id, name, email, age)

  if user
    user.to_h.to_json
  else
    status 404
    { error: "User not found" }.to_json
  end
rescue => e
  status 400
  { error: e.message }.to_json
end

delete "/users/:id" do
  id = params[:id]
  deleted = user_service.delete(id)

  if deleted
    { message: "User #{id} deleted" }.to_json
  else
    status 404
    { error: "User not found" }.to_json
  end
end

get "/users/search" do
  term = params[:q]
  raise "Missing search query parameter 'q'" if term.nil?

  users = user_service.search(term)
  users.map(&:to_h).to_json
rescue => e
  status 400
  { error: e.message }.to_json
end

get "/users/stream" do
  content_type "application/x-ndjson"

  stream(:keep_open) do |out|
    user_handler.stream_users.each do |user|
      out << user.to_json + "\n"
    end
  end
end

get "/users/count" do
  count = user_handler.async_count.wait
  { count: count }.to_json
end

post "/users/bulk" do
  data = JSON.parse(request.body.read)
  users_data = data["users"]

  raise "Missing users array" if users_data.nil?

  users = user_service.bulk_create(users_data)
  status 201
  users.map(&:to_h).to_json
rescue => e
  status 400
  { error: e.message }.to_json
end
