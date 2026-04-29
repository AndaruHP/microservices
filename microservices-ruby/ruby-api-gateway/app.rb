require "sinatra"
require "json"
require "rack-proxy"
require_relative "gateway"
require_relative "middleware"
require_relative "config"

set :port, 8080
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"
set :logging, true

before do
  content_type :json
  logger.info "#{request.request_method} #{request.path_info}"
  RateLimiter.check!(request.ip)
end

get "/" do
  {
    service: "ruby-api-gateway",
    version: "1.0.0",
    upstreams: GatewayConfig.upstreams.keys,
    routes: GatewayConfig.routes,
  }.to_json
end

get "/health" do
  { status: "ok", uptime: (Time.now - GatewayConfig.start_time).to_i }.to_json
end

get "/api/orders/**" do
  Gateway.proxy_request("orders", request, response)
end

post "/api/orders" do
  Gateway.proxy_request("orders", request, response)
end

get "/api/orders/:id" do
  Gateway.proxy_request("orders", request, response)
end

put "/api/orders/:id" do
  Gateway.proxy_request("orders", request, response)
end

delete "/api/orders/:id" do
  Gateway.proxy_request("orders", request, response)
end

get "/api/users/**" do
  Gateway.proxy_request("users", request, response)
end

post "/api/users" do
  Gateway.proxy_request("users", request, response)
end

get "/api/users/:id" do
  Gateway.proxy_request("users", request, response)
end

put "/api/users/:id" do
  Gateway.proxy_request("users", request, response)
end

delete "/api/users/:id" do
  Gateway.proxy_request("users", request, response)
end

get "/api/products/**" do
  Gateway.proxy_request("products", request, response)
end

post "/api/products" do
  Gateway.proxy_request("products", request, response)
end

get "/api/products/:id" do
  Gateway.proxy_request("products", request, response)
end

put "/api/products/:id" do
  Gateway.proxy_request("products", request, response)
end

delete "/api/products/:id" do
  Gateway.proxy_request("products", request, response)
end

not_found do
  status 404
  { error: "Route not found", path: request.path_info }.to_json
end

error do
  logger.error "Gateway error: #{env['sinatra.error'].message}"
  status 502
  { error: "Bad gateway", message: env['sinatra.error'].message }.to_json
end
