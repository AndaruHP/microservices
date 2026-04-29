require "rack/test"
require_relative "../app"

RSpec.describe "BookSchema" do
  include Rack::Test::Methods

  def app
    Sinatra::Application
  end

  describe "POST /graphql" do
    it "returns books" do
      post "/graphql", { query: "{ books { id title } }" }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["data"]["books"]).to be_an(Array)
      expect(data["data"]["books"].first["title"]).to eq("Design Patterns")
    end

    it "returns a single book" do
      post "/graphql", { query: '{ book(id: "1") { id title } }' }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["data"]["book"]["id"]).to eq("1")
    end

    it "creates a book" do
      post "/graphql", { query: 'mutation { createBook(title: "Test", authorId: "1") { id title } }' }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["data"]["createBook"]["title"]).to eq("Test")
    end

    it "deletes a book" do
      post "/graphql", { query: 'mutation { deleteBook(id: "1") { id } }' }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["data"]["deleteBook"]["id"]).to eq("1")
    end
  end

  describe "GET /" do
    it "returns health info" do
      get "/"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["service"]).to eq("ruby-graphql")
    end
  end
end
