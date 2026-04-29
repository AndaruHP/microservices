require "sinatra"
require "json"
require "sequel"
require_relative "models"
require_relative "repository"
require_relative "order_service"
require_relative "saga_service"
require_relative "outbox_service"
require_relative "event_listener"

set :port, 8086
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"
set :logging, true

DB_URL = ENV["DATABASE_URL"] || "postgres://postgres:postgres@localhost:5432/saga_db"
KAFKA_BROKERS = ENV["KAFKA_BROKERS"] || "localhost:9092"

configure do
  Sequel.connect(DB_URL)
  Repository.create_tables
  EventListener.start(KAFKA_BROKERS)
end

before do
  content_type :json
  logger.info "#{request.request_method} #{request.path_info}"
end

get "/" do
  {
    service: "ruby-saga",
    version: "1.0.0",
    features: ["saga-pattern", "transactional-outbox", "kafka-events"],
    steps: ["create-order", "process-payment", "ship-order"],
    compensations: ["refund-payment", "cancel-order"],
  }.to_json
end

post "/orders" do
  data = JSON.parse(request.body.read)
  order = OrderService.create_order(
    customer: data["customer"],
    items: data["items"],
    total: data["total"],
  )
  status 201
  order.to_json
rescue => e
  logger.error "Order creation failed: #{e.message}"
  status 500
  { error: e.message }.to_json
end

get "/orders/:id" do
  order = Repository.find_order(params[:id])
  if order
    order.to_json
  else
    status 404
    { error: "Order not found" }.to_json
  end
end

get "/orders" do
  Repository.all_orders.to_json
end

at_exit do
  EventListener.stop
end
