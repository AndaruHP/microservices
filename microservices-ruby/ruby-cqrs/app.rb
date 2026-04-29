require "sinatra"
require "json"
require_relative "models"
require_relative "event_store"
require_relative "aggregate"
require_relative "command_handler"
require_relative "query_handler"

set :port, 8087
set :bind, "0.0.0.0"
set :json_content_type, :json

event_store = EventStore.new
aggregate_root = AggregateRoot.new(event_store)
command_handler = CommandHandler.new(aggregate_root)
query_handler = QueryHandler.new(aggregate_root, event_store)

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

post "/products" do
  data = JSON.parse(request.body.read)
  id = data["id"]
  name = data["name"]
  price = data["price"]

  raise "Missing id" if id.nil?
  raise "Missing name" if name.nil?
  raise "Missing price" if price.nil?

  product = command_handler.create_product(id, name, price)
  status 201
  product.to_h.to_json
rescue => e
  status 400
  { error: e.message }.to_json
end

put "/products/:id" do
  data = JSON.parse(request.body.read)
  id = params[:id]

  if data.key?("name")
    product = command_handler.update_product_name(id, data["name"])
  elsif data.key?("price")
    product = command_handler.update_product_price(id, data["price"])
  else
    raise "No valid fields to update"
  end

  product.to_h.to_json
rescue => e
  status 400
  { error: e.message }.to_json
end

delete "/products/:id" do
  id = params[:id]
  command_handler.delete_product(id)
  { message: "Product #{id} deleted" }.to_json
rescue => e
  status 400
  { error: e.message }.to_json
end

get "/products/:id" do
  id = params[:id]
  product = query_handler.get_product(id)

  if product
    product.to_json
  else
    status 404
    { error: "Product not found" }.to_json
  end
end

get "/products" do
  products = query_handler.list_products
  products.to_json
end

get "/products/:id/history" do
  id = params[:id]
  history = query_handler.get_product_history(id)
  history.to_json
end

get "/events" do
  events = query_handler.all_events
  events.to_json
end
