require "rspec"
require "rack/test"
require "json"
require "testcontainers"

require_relative "../app"

RSpec.describe "Product API" do
  include Rack::Test::Methods

  let(:container) do
    Testcontainers::Container.new("postgres:15-alpine")
      .with_exposed_ports(5432)
      .with_env("POSTGRES_DB", "testdb")
      .with_env("POSTGRES_USER", "testuser")
      .with_env("POSTGRES_PASSWORD", "testpass")
      .with_wait_strategy(Testcontainers::WaitForLog.new("database system is ready to accept connections"))
  end

  before(:all) do
    container.start
    ENV["DATABASE_URL"] = container.connection_url("postgres", 5432, "testdb", "testuser", "testpass")
  end

  after(:all) do
    container.stop
  end

  def app
    Sinatra::Application
  end

  describe "POST /products" do
    it "creates a new product" do
      post "/products", { name: "Widget", price: 9.99, category: "gadgets" }.to_json,
           "CONTENT_TYPE" => "application/json"

      expect(last_response.status).to eq(201)
      body = JSON.parse(last_response.body)
      expect(body["name"]).to eq("Widget")
      expect(body["price"]).to eq(9.99)
      expect(body["id"]).not_to be_nil
    end

    it "returns 400 for missing fields" do
      post "/products", { name: "Widget" }.to_json,
           "CONTENT_TYPE" => "application/json"

      expect(last_response.status).to eq(400)
      body = JSON.parse(last_response.body)
      expect(body["error"]).to eq("Missing required fields")
    end

    it "returns 400 for invalid JSON" do
      post "/products", "not json", "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(400)
    end
  end

  describe "GET /products/:id" do
    it "returns a product by id" do
      post "/products", { name: "Gadget", price: 19.99 }.to_json,
           "CONTENT_TYPE" => "application/json"
      product_id = JSON.parse(last_response.body)["id"]

      get "/products/#{product_id}"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["name"]).to eq("Gadget")
    end

    it "returns 404 for non-existent product" do
      get "/products/9999"
      expect(last_response.status).to eq(404)
    end
  end

  describe "PUT /products/:id" do
    it "updates a product" do
      post "/products", { name: "Old", price: 5.0 }.to_json,
           "CONTENT_TYPE" => "application/json"
      product_id = JSON.parse(last_response.body)["id"]

      put "/products/#{product_id}", { name: "New", price: 10.0 }.to_json,
          "CONTENT_TYPE" => "application/json"

      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["name"]).to eq("New")
      expect(body["price"]).to eq(10.0)
    end
  end

  describe "DELETE /products/:id" do
    it "deletes a product" do
      post "/products", { name: "ToDelete", price: 1.0 }.to_json,
           "CONTENT_TYPE" => "application/json"
      product_id = JSON.parse(last_response.body)["id"]

      delete "/products/#{product_id}"
      expect(last_response.status).to eq(200)

      get "/products/#{product_id}"
      expect(last_response.status).to eq(404)
    end
  end

  describe "GET /products" do
    it "lists all products" do
      post "/products", { name: "A", price: 1.0 }.to_json, "CONTENT_TYPE" => "application/json"
      post "/products", { name: "B", price: 2.0 }.to_json, "CONTENT_TYPE" => "application/json"

      get "/products"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["products"].length).to be >= 2
    end
  end
end
