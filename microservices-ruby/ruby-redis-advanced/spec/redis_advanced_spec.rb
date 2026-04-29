require "rspec"
require "rack/test"
require "json"

RSpec.describe "Redis Advanced API" do
  include Rack::Test::Methods

  def app
    Sinatra::Application
  end

  describe "POST /data/:key" do
    it "stores data" do
      post "/data/test_key", { value: "test_value" }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["stored"]).to be true
    end

    it "returns error for missing value" do
      post "/data/test_key", {}.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(400)
    end
  end

  describe "GET /data/:key" do
    before do
      post "/data/get_test", { value: "hello" }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "retrieves stored data" do
      get "/data/get_test"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["value"]).to eq("hello")
    end

    it "returns 404 for missing key" do
      get "/data/nonexistent"
      expect(last_response.status).to eq(404)
    end
  end

  describe "DELETE /data/:key" do
    before do
      post "/data/del_test", { value: "delete me" }.to_json, "CONTENT_TYPE" => "application/json"
    end

    it "deletes data" do
      delete "/data/del_test"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["deleted"]).to be true
    end
  end

  describe "POST /data/notify" do
    it "publishes notification" do
      post "/data/notify", { channel: "test", message: "hello" }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body["notified"]).to be true
    end
  end

  describe "GET /rate-limit/:client_id" do
    it "checks rate limit" do
      get "/rate-limit/client-test"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("allowed")
    end

    it "accepts custom max requests" do
      get "/rate-limit/client-test-2", { max: 5 }
      expect(last_response.status).to eq(200)
    end
  end

  describe "POST /locks/acquire/:lock_key" do
    it "acquires a lock" do
      post "/locks/acquire/test-lock", { client_id: "worker-1" }.to_json, "CONTENT_TYPE" => "application/json"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("acquired")
    end
  end

  describe "POST /locks/execute/:lock_key" do
    it "executes with lock" do
      post "/locks/execute/exec-lock"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("executed")
    end
  end
end
