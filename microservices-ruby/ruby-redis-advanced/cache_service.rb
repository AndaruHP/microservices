require_relative "redis_config"

class CacheService
  DEFAULT_TTL = 300

  def initialize(default_ttl = DEFAULT_TTL)
    @default_ttl = default_ttl
  end

  def get(key)
    redis = get_redis
    value = redis.get("cache:#{key}")

    if value
      puts "[CacheService] HIT: #{key}"
      JSON.parse(value)
    else
      puts "[CacheService] MISS: #{key}"
      nil
    end
  end

  def set(key, value, ttl = @default_ttl)
    redis = get_redis
    redis.setex("cache:#{key}", ttl, value.to_json)
    puts "[CacheService] SET: #{key} (TTL: #{ttl}s)"
    { cached: true, key: key, ttl: ttl }
  end

  def delete(key)
    redis = get_redis
    deleted = redis.del("cache:#{key}")
    puts "[CacheService] DELETE: #{key} (deleted: #{deleted > 0})"
    { deleted: deleted > 0, key: key }
  end

  def clear_all
    redis = get_redis
    keys = redis.keys("cache:*")
    return { cleared: 0 } if keys.empty?

    redis.del(*keys)
    puts "[CacheService] Cleared #{keys.length} keys"
    { cleared: keys.length }
  end
end
