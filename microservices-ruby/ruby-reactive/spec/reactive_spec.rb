require "rspec"
require "rack/test"
require "json"

RSpec.describe "Reactive API" do
  include Rack::Test::Methods

  def app
    Sinatra::Application
  end

  describe "POST /users" do
    it "creates a user" do
      post "/users", { name: "Test User", email: "test@example.com", age: 25 }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(201)
      body = JSON.parse(last_response.body)
      expect(body["name"]).to eq("Test User")
      expect(body["email"]).to eq("test@example.com")
    end

    it "returns error for missing fields" do
      post "/users", { name: "No Email" }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(400)
    end
  end

  describe "GET /users" do
    it "lists all users" do
      get "/users"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to be_an(Array)
    end
  end

  describe "GET /users/count" do
    it "returns user count" do
      get "/users/count"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("count")
    end
  end

  describe "GET /users/search" do
    before do
      post "/users", { name: "SearchMe", email: "search@example.com", age: 30 }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "searches users by name" do
      get "/users/search", { q: "SearchMe" }
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body.length).to be >= 1
    end

    it "returns error for missing query" do
      get "/users/search"
      expect(last_response.status).to eq(400)
    end
  end

  describe "PUT /users/:id" do
    before do
      post "/users", { name: "ToUpdate", email: "update@example.com", age: 20 }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "updates a user" do
      put "/users/1", { name: "Updated", email: "updated@example.com", age: 21 }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["name"]).to eq("Updated")
    end
  end

  describe "DELETE /users/:id" do
    before do
      post "/users", { name: "ToDelete", email: "delete@example.com", age: 22 }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "deletes a user" do
      delete "/users/1"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("message")
    end
  end

  describe "POST /users/bulk" do
    it "bulk creates users" do
      users = [
        { name: "Bulk1", email: "bulk1@example.com", age: 20 },
        { name: "Bulk2", email: "bulk2@example.com", age: 21 }
      ]
      post "/users/bulk", { users: users }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(201)
      body = JSON.parse(last_response.body)
      expect(body.length).to eq(2)
    end
  end

  describe "GET /users/stream" do
    it "streams users as NDJSON" do
      get "/users/stream"
      expect(last_response.status).to eq(200)
      expect(last_response.headers["Content-Type"]).to include("application/x-ndjson")
    end
  end
end
