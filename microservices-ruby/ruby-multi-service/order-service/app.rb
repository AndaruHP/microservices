require "sinatra"
require "json"
require "logger"
require_relative "../shared/models"

set :port, 8094
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"

LOGGER = Logger.new($stdout)
LOGGER.level = Logger::INFO

ORDERS = {}
COUNTER = 0
MUTEX = Mutex.new

post "/orders" do
  content_type :json
  begin
    body = JSON.parse(request.body.read)
    required = %w[customer product quantity]
    missing = required.reject { |f| body[f] }
    if missing.any?
      status 400
      return { error: "Missing required fields", fields: missing }.to_json
    end

    MUTEX.synchronize { COUNTER += 1 }
    order = Order.new(
      id: COUNTER,
      customer: body["customer"],
      product: body["product"],
      quantity: body["quantity"].to_i
    )
    ORDERS[COUNTER] = order

    LOGGER.info "Order created: id=#{order.id}"
    status 201
    order.to_h.to_json
  rescue JSON::ParserError
    status 400
    { error: "Invalid JSON" }.to_json
  rescue => e
    LOGGER.error "Failed to create order: #{e.message}"
    status 500
    { error: "Internal Server Error" }.to_json
  end
end

get "/orders/:id" do
  content_type :json
  order = ORDERS[params[:id].to_i]
  if order
    order.to_h.to_json
  else
    status 404
    { error: "Order not found", id: params[:id] }.to_json
  end
end

get "/health" do
  content_type :json
  { service: "order-service", status: "healthy", port: 8094 }.to_json
end
