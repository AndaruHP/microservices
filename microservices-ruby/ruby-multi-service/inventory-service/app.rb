require "sinatra"
require "json"
require "logger"
require_relative "../shared/models"

set :port, 8095
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"

LOGGER = Logger.new($stdout)
LOGGER.level = Logger::INFO

INVENTORY = {}
COUNTER = 0
MUTEX = Mutex.new

post "/inventory" do
  content_type :json
  begin
    body = JSON.parse(request.body.read)
    required = %w[product quantity]
    missing = required.reject { |f| body[f] }
    if missing.any?
      status 400
      return { error: "Missing required fields", fields: missing }.to_json
    end

    MUTEX.synchronize { COUNTER += 1 }
    item = InventoryItem.new(
      id: COUNTER,
      product: body["product"],
      quantity: body["quantity"].to_i,
      warehouse: body["warehouse"] || "main"
    )
    INVENTORY[COUNTER] = item

    LOGGER.info "Inventory item created: id=#{item.id}"
    status 201
    item.to_h.to_json
  rescue JSON::ParserError
    status 400
    { error: "Invalid JSON" }.to_json
  rescue => e
    LOGGER.error "Failed to create inventory item: #{e.message}"
    status 500
    { error: "Internal Server Error" }.to_json
  end
end

get "/inventory/:id" do
  content_type :json
  item = INVENTORY[params[:id].to_i]
  if item
    item.to_h.to_json
  else
    status 404
    { error: "Inventory item not found", id: params[:id] }.to_json
  end
end

put "/inventory/:id" do
  content_type :json
  begin
    body = JSON.parse(request.body.read)
    item = INVENTORY[params[:id].to_i]
    if item
      item.quantity = body["quantity"].to_i if body["quantity"]
      item.warehouse = body["warehouse"] if body["warehouse"]
      item.to_h.to_json
    else
      status 404
      { error: "Inventory item not found", id: params[:id] }.to_json
    end
  rescue JSON::ParserError
    status 400
    { error: "Invalid JSON" }.to_json
  end
end

get "/inventory" do
  content_type :json
  { items: INVENTORY.values.map(&:to_h) }.to_json
end

get "/health" do
  content_type :json
  { service: "inventory-service", status: "healthy", port: 8095 }.to_json
end
