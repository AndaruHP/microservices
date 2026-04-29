require "sinatra"
require "json"
require "securerandom"
require_relative "redis_config"
require_relative "lock_service"
require_relative "rate_limiter"
require_relative "cache_service"
require_relative "pubsub"

set :port, 8088
set :bind, "0.0.0.0"
set :json_content_type, :json

lock_service = LockService.new
rate_limiter = RateLimiter.new
cache_service = CacheService.new
pubsub = PubSubService.new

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

get "/data/:key" do
  key = params[:key]
  cached = cache_service.get(key)

  if cached
    cached.to_json
  else
    redis = get_redis
    value = redis.get("data:#{key}")

    if value
      cache_service.set(key, { value: value }, 60)
      { key: key, value: value, source: "redis" }.to_json
    else
      status 404
      { error: "Key not found" }.to_json
    end
  end
end

post "/data/:key" do
  key = params[:key]
  data = JSON.parse(request.body.read)
  value = data["value"]

  raise "Missing value" if value.nil?

  redis = get_redis
  redis.set("data:#{key}", value.to_s)
  cache_service.delete(key)

  puts "[Data] SET #{key}=#{value}"
  { key: key, value: value, stored: true }.to_json
rescue => e
  status 400
  { error: e.message }.to_json
end

delete "/data/:key" do
  key = params[:key]
  redis = get_redis
  deleted = redis.del("data:#{key}")
  cache_service.delete(key)

  { deleted: deleted > 0, key: key }.to_json
end

post "/data/notify" do
  data = JSON.parse(request.body.read)
  channel = data["channel"]
  message = data["message"]

  raise "Missing channel or message" if channel.nil? || message.nil?

  pubsub.notify(channel, message)
  { notified: true, channel: channel, message: message }.to_json
rescue => e
  status 400
  { error: e.message }.to_json
end

get "/rate-limit/:client_id" do
  client_id = params[:client_id]
  max_requests = (params[:max] || 10).to_i
  result = rate_limiter.check_rate_limit(client_id, max_requests)
  result.to_json
end

post "/locks/acquire/:lock_key" do
  lock_key = params[:lock_key]
  data = JSON.parse(request.body.read) rescue {}
  client_id = data["client_id"]
  result = lock_service.acquire(lock_key, client_id)
  result.to_json
end

post "/locks/execute/:lock_key" do
  lock_key = params[:lock_key]
  result = lock_service.execute_with_lock(lock_key) do
    { executed: true, lock_key: lock_key, timestamp: Time.now.iso8601 }
  end
  result.to_json
end
