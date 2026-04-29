require "sinatra"
require "json"
require "logger"
require_relative "tracing"
require_relative "order_handler"

set :port, 8092
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"

LOGGER = Logger.new($stdout)
LOGGER.level = Logger::INFO

configure do
  Tracing.init
end

OrderHandler.register(self, LOGGER)

before do
  Tracing.log_request(request.request_method, request.path_info)
end

error do
  Tracing.record_error(env["sinatra.error"])
  status 500
  { error: "Internal Server Error", message: env["sinatra.error"].message }.to_json
end
