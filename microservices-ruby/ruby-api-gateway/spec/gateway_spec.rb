require "rack/test"
require_relative "../app"

RSpec.describe "API Gateway" do
  include Rack::Test::Methods

  def app
    Sinatra::Application
  end

  describe "GET /" do
    it "returns gateway info" do
      get "/"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["service"]).to eq("ruby-api-gateway")
      expect(data["upstreams"]).to include("orders", "users", "products")
    end
  end

  describe "GET /health" do
    it "returns health status" do
      get "/health"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["status"]).to eq("ok")
    end
  end

  describe "unknown routes" do
    it "returns 404" do
      get "/api/unknown"
      expect(last_response.status).to eq(404)
      data = JSON.parse(last_response.body)
      expect(data["error"]).to eq("Route not found")
    end
  end
end
