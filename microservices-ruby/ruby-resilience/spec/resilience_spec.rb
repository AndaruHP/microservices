require "rspec"
require "rack/test"
require "json"

RSpec.describe "Resilience API" do
  include Rack::Test::Methods

  def app
    Sinatra::Application
  end

  describe "POST /resilience/circuit-breaker" do
    it "succeeds when circuit is closed" do
      post "/resilience/circuit-breaker"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("message")
    end
  end

  describe "POST /resilience/bulkhead" do
    it "processes request via bulkhead" do
      post "/resilience/bulkhead"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("message")
    end
  end

  describe "POST /resilience/rate-limiter" do
    it "allows request within limit" do
      post "/resilience/rate-limiter"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("stats")
    end

    it "rejects when rate limit exceeded" do
      15.times { post "/resilience/rate-limiter" }
      expect(last_response.status).to eq(429)
    end
  end

  describe "POST /resilience/time-limiter" do
    it "completes within time limit" do
      post "/resilience/time-limiter"
      expect(last_response.status).to eq(200)
      body = JSON.parse(last_response.body)
      expect(body).to have_key("message")
    end
  end

  describe "External Service" do
    describe "POST /resilience/external-service/fail" do
      it "sets service to fail mode" do
        post "/resilience/external-service/fail"
        expect(last_response.status).to eq(200)
        body = JSON.parse(last_response.body)
        expect(body["status"]["fail_mode"]).to be true
      end
    end

    describe "POST /resilience/external-service/recover" do
      it "recovers the service" do
        post "/resilience/external-service/fail"
        post "/resilience/external-service/recover"
        body = JSON.parse(last_response.body)
        expect(body["status"]["fail_mode"]).to be false
      end
    end

    describe "GET /resilience/external-service/count" do
      it "returns service stats" do
        get "/resilience/external-service/count"
        expect(last_response.status).to eq(200)
        body = JSON.parse(last_response.body)
        expect(body).to have_key("call_count")
      end
    end
  end
end
