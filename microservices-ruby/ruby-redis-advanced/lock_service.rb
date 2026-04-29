require_relative "redis_config"

class LockService
  LOCK_TTL = 10
  ACQUIRE_TIMEOUT = 5

  def acquire(lock_key, client_id = nil)
    client_id ||= SecureRandom.uuid
    redis = get_redis
    acquired = redis.set("lock:#{lock_key}", client_id, nx: true, ex: LOCK_TTL)

    if acquired
      puts "[LockService] Acquired lock: #{lock_key} for #{client_id}"
      { acquired: true, client_id: client_id, ttl: LOCK_TTL }
    else
      current = redis.get("lock:#{lock_key}")
      puts "[LockService] Lock already held: #{lock_key} by #{current}"
      { acquired: false, held_by: current }
    end
  end

  def release(lock_key, client_id)
    redis = get_redis
    current = redis.get("lock:#{lock_key}")

    if current == client_id
      redis.del("lock:#{lock_key}")
      puts "[LockService] Released lock: #{lock_key}"
      { released: true }
    else
      puts "[LockService] Cannot release lock: #{lock_key} (held by #{current})"
      { released: false, error: "Lock not owned by client" }
    end
  end

  def execute_with_lock(lock_key)
    result = acquire(lock_key)
    return { error: "Could not acquire lock", lock_info: result } unless result[:acquired]

    begin
      yield
    ensure
      release(lock_key, result[:client_id])
    end
  end
end
