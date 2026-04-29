require_relative "redis_config"

class RateLimiter
  WINDOW_SIZE = 60

  def initialize(window_size = WINDOW_SIZE)
    @window_size = window_size
  end

  def check_rate_limit(client_id, max_requests = 10)
    redis = get_redis
    key = "rate_limit:#{client_id}"
    now = Time.now.to_i

    redis.multi do |pipe|
      pipe.zremrangebyscore(key, 0, now - @window_size)
      pipe.zadd(key, now, "#{now}-#{SecureRandom.uuid}")
      pipe.zcard(key)
      pipe.expire(key, @window_size * 2)
    end

    _, _, count, _ = redis.multi {}

    count = redis.zcard(key)
    allowed = count <= max_requests

    puts "[RateLimiter] #{client_id}: #{count}/#{max_requests} requests (allowed: #{allowed})"

    {
      client_id: client_id,
      current_count: count,
      max_requests: max_requests,
      allowed: allowed,
      window_seconds: @window_size
    }
  end

  def reset(client_id)
    redis = get_redis
    redis.del("rate_limit:#{client_id}")
    { reset: true, client_id: client_id }
  end
end
