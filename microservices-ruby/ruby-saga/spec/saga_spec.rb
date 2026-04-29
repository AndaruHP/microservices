require "rack/test"
require "sequel"
require_relative "../app"

RSpec.describe "Saga API" do
  include Rack::Test::Methods

  def app
    Sinatra::Application
  end

  describe "GET /" do
    it "returns service info" do
      get "/"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["service"]).to eq("ruby-saga")
      expect(data["features"]).to include("saga-pattern")
    end
  end

  describe "POST /orders" do
    it "creates an order and returns 201" do
      post "/orders", {
        customer: "Test User",
        items: [{ product: "Widget", quantity: 1, price: 9.99 }],
        total: 9.99,
      }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(201)
      data = JSON.parse(last_response.body)
      expect(data["customer"]).to eq("Test User")
      expect(data["status"]).to eq("completed")
    end
  end

  describe "GET /orders" do
    it "returns list of orders" do
      get "/orders"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data).to be_an(Array)
    end
  end
end
