require "sinatra"
require "json"
require "logger"
require "faraday"

set :port, 8096
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"

LOGGER = Logger.new($stdout)
LOGGER.level = Logger::INFO

ORDER_SERVICE_URL = ENV["ORDER_SERVICE_URL"] || "http://localhost:8094"
INVENTORY_SERVICE_URL = ENV["INVENTORY_SERVICE_URL"] || "http://localhost:8095"

order_conn = Faraday.new(url: ORDER_SERVICE_URL)
inventory_conn = Faraday.new(url: INVENTORY_SERVICE_URL)

post "/orders" do
  content_type :json
  begin
    body = JSON.parse(request.body.read)
    response = order_conn.post("/orders", body.to_json) do |req|
      req.headers["Content-Type"] = "application/json"
    end

    if response.status == 201
      order = JSON.parse(response.body)
      inventory_conn.put("/inventory/#{order['product']}", {
        "product" => order["product"],
        "quantity" => -order["quantity"]
      }.to_json) do |req|
        req.headers["Content-Type"] = "application/json"
      end
      status 201
      { order: order, message: "Order placed and inventory updated" }.to_json
    else
      status response.status
      { error: JSON.parse(response.body) }.to_json
    end
  rescue => e
    LOGGER.error "Gateway error: #{e.message}"
    status 502
    { error: "Gateway error", message: e.message }.to_json
  end
end

get "/orders/:id" do
  content_type :json
  begin
    response = order_conn.get("/orders/#{params[:id]}")
    if response.status == 200
      response.body
    else
      status response.status
      response.body
    end
  rescue => e
    LOGGER.error "Gateway error: #{e.message}"
    status 502
    { error: "Gateway error", message: e.message }.to_json
  end
end

get "/inventory" do
  content_type :json
  begin
    response = inventory_conn.get("/inventory")
    response.body
  rescue => e
    LOGGER.error "Gateway error: #{e.message}"
    status 502
    { error: "Gateway error", message: e.message }.to_json
  end
end

get "/health" do
  content_type :json
  { service: "gateway", status: "healthy", port: 8096 }.to_json
end
