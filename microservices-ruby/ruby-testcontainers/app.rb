require "sinatra"
require "json"
require "logger"
require_relative "product_handler"

set :port, 8093
set :bind, "0.0.0.0"
set :environment, ENV["RACK_ENV"] || "development"

LOGGER = Logger.new($stdout)
LOGGER.level = Logger::INFO

ProductHandler.register(self, LOGGER)

error do
  status 500
  { error: "Internal Server Error", message: env["sinatra.error"].message }.to_json
end
