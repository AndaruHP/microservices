require "sinatra"
require "json"
require_relative "circuit_breaker"
require_relative "bulkhead"
require_relative "rate_limiter"
require_relative "retry"
require_relative "time_limiter"
require_relative "external_service"

set :port, 8089
set :bind, "0.0.0.0"
set :json_content_type, :json

circuit_breaker = CircuitBreaker.new(name: "api-breaker", failure_threshold: 3, recovery_timeout: 15)
bulkhead = Bulkhead.new(name: "api-bulkhead", max_concurrent: 5)
rate_limiter = RateLimiter.new(name: "api-ratelimit", max_requests: 10, window_seconds: 60)
retry_handler = Retry.new(name: "api-retry", max_retries: 3, initial_delay: 0.5)
time_limiter = TimeLimiter.new(name: "api-timelimit", timeout_seconds: 5)

external_service = ExternalService.new

set :circuit_breaker, circuit_breaker
set :bulkhead, bulkhead
set :rate_limiter, rate_limiter
set :retry_handler, retry_handler
set :time_limiter, time_limiter
set :external_service, external_service

before do
  content_type :json
  puts "[#{Time.now.iso8601}] #{request.request_method} #{request.path_info}"
end

not_found do
  status 404
  { error: "Not Found", message: "The requested resource was not found" }.to_json
end

error do
  status 500
  { error: "Internal Server Error", message: env["sinatra.error"].message }.to_json
end

post "/resilience/circuit-breaker" do
  cb = settings.circuit_breaker

  begin
    result = cb.execute do
      { message: "Request succeeded via circuit breaker", timestamp: Time.now.iso8601 }
    end
    result.to_json
  rescue CircuitBreakerOpenError => e
    status 503
    { error: e.message, stats: cb.stats }.to_json
  end
end

post "/resilience/bulkhead" do
  bh = settings.bulkhead

  begin
    result = bh.execute do
      sleep(0.1)
      { message: "Request processed via bulkhead", timestamp: Time.now.iso8601 }
    end
    result.to_json
  rescue => e
    status 503
    { error: "Bulkhead capacity exceeded", stats: bh.stats }.to_json
  end
end

post "/resilience/rate-limiter" do
  rl = settings.rate_limiter

  if rl.allow?
    { message: "Request allowed", stats: rl.stats }.to_json
  else
    status 429
    { error: "Rate limit exceeded", stats: rl.stats }.to_json
  end
end

post "/resilience/time-limiter" do
  tl = settings.time_limiter

  begin
    result = tl.execute do
      sleep(0.1)
      { message: "Request completed within time limit", timestamp: Time.now.iso8601 }
    end
    result.to_json
  rescue TimeLimitExceededError => e
    status 504
    { error: e.message }.to_json
  end
end

post "/resilience/external-service/fail" do
  es = settings.external_service
  es.fail!
  { message: "External service set to FAIL mode", status: es.status }.to_json
end

post "/resilience/external-service/recover" do
  es = settings.external_service
  es.recover!
  { message: "External service set to RECOVER mode", status: es.status }.to_json
end

get "/resilience/external-service/count" do
  es = settings.external_service
  es.status.to_json
end
