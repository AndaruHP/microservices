require "redis"
require "json"
require "thread"

$redis = nil
$redis_mutex = Mutex.new

def get_redis
  $redis_mutex.synchronize do
    unless $redis
      $redis = Redis.new(url: ENV.fetch("REDIS_URL", "redis://localhost:6379/0"))
      puts "[Redis] Connected to #{$redis.ping}"
    end
    $redis
  end
end

def with_redis
  begin
    yield get_redis
  rescue Redis::CannotConnectError => e
    puts "[Redis] Connection failed: #{e.message}"
    raise
  end
end
