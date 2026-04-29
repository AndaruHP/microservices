require "rack/test"
require_relative "../app"

RSpec.describe "SSE API" do
  include Rack::Test::Methods

  def app
    Sinatra::Application
  end

  describe "GET /" do
    it "returns health info" do
      get "/"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["service"]).to eq("ruby-sse")
    end
  end

  describe "GET /events" do
    it "returns events list" do
      get "/events"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data).to be_an(Array)
    end
  end

  describe "GET /events/count" do
    it "returns event count" do
      get "/events/count"
      expect(last_response.status).to eq(200)
      data = JSON.parse(last_response.body)
      expect(data["count"]).to be_a(Integer)
    end
  end

  describe "POST /events/publish" do
    it "publishes a custom event" do
      post "/events/publish", { type: "order", payload: { orderId: "123" } }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(201)
      data = JSON.parse(last_response.body)
      expect(data["type"]).to eq("order")
    end
  end
end
