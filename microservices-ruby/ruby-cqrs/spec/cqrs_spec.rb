require "rspec"
require "rack/test"
require_relative "../app"

RSpec.describe "CQRS API" do
  include Rack::Test::Methods

  def app
    Sinatra::Application
  end

  before do
    # Reset state
    EventStore.new.tap do |es|
      allow(EventStore).to receive(:new).and_return(es)
    end
  end

  describe "POST /products" do
    it "creates a product" do
      post "/products", { id: 1, name: "Laptop", price: 999.99 }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(201)
      body = JSON.parse(last_response.body)
      expect(body["name"]).to eq("Laptop")
      expect(body["price"]).to eq(999.99)
    end

    it "returns error for missing fields" do
      post "/products", { id: 2 }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(400)
    end

    it "returns error for duplicate id" do
      post "/products", { id: 3, name: "Mouse", price: 29.99 }.to_json, "CONTENT_TYPE" => "application/json"
      post "/products", { id: 3, name: "Mouse2", price: 39.99 }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(400)
    end
  end

  describe "GET /products/:id" do
    before do
      post "/products", { id: 10, name: "Keyboard", price: 79.99 }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "returns product by id" do
      get "/products/10"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["name"]).to eq("Keyboard")
    end

    it "returns 404 for missing product" do
      get "/products/999"
      expect(last_response.status).to eq(404)
    end
  end

  describe "GET /products" do
    before do
      post "/products", { id: 20, name: "Monitor", price: 299.99 }.to_json, "CONTENT_TYPE" => "application/json"
      post "/products", { id: 21, name: "Webcam", price: 59.99 }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "lists all products" do
      get "/products"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body.length).to be >= 2
    end
  end

  describe "PUT /products/:id" do
    before do
      post "/products", { id: 30, name: "Headset", price: 149.99 }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "updates product name" do
      put "/products/30", { name: "Gaming Headset" }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["name"]).to eq("Gaming Headset")
    end

    it "updates product price" do
      put "/products/30", { price: 199.99 }.to_json, "CONTENT_TYPE" => "application/json"
      body = JSON.parse(last_response.body)
      expect(body["price"]).to eq(199.99)
    end
  end

  describe "DELETE /products/:id" do
    before do
      post "/products", { id: 40, name: "USB Hub", price: 39.99 }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "deletes a product" do
      delete "/products/40"
      expect(last_response.status).to eq(200)
      get "/products/40"
      expect(last_response.status).to eq(404)
    end
  end

  describe "Event Sourcing" do
    before do
      post "/products", { id: 50, name: "SSD", price: 89.99 }.to_json, "CONTENT_TYPE" => "application/json"
      put "/products/50", { price: 99.99 }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "tracks product history" do
      get "/products/50/history"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body.length).to eq(2)
      expect(body[0]["event_type"]).to eq("ProductCreated")
      expect(body[1]["event_type"]).to eq("ProductPriceUpdated")
    end

    it "lists all events" do
      get "/events"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body.length).to be >= 2
    end
  end
end
