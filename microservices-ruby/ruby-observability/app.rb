require "sinatra"
require "json"
require "logger"
require_relative "metrics"
require_relative "health"
require_relative "order_handler"

set :port, 8091
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"

LOGGER = Logger.new($stdout)
LOGGER.level = Logger::INFO

configure do
  Metrics.init
end

OrderHandler.register(self, LOGGER)
Health.register(self, LOGGER)

before do
  Metrics.http_requests_total.increment(labels: { method: request.request_method, path: request.path_info })
  @request_timer = Metrics.http_request_duration.start
end

after do
  if @request_timer
    Metrics.http_request_duration.observe(@request_timer)
  end
end

error do
  Metrics.app_errors_total.increment(labels: { error: env["sinatra.error"].class.name })
  status 500
  { error: "Internal Server Error", message: env["sinatra.error"].message }.to_json
end
