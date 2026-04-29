class RateLimiter
  MAX_REQUESTS = 100
  WINDOW_SECONDS = 60

  @requests = Hash.new { |h, k| h[k] = [] }
  @mutex = Mutex.new

  class << self
    def check!(ip)
      now = Time.now.to_f
      @mutex.synchronize do
        timestamps = @requests[ip]
        timestamps.reject! { |t| now - t > WINDOW_SECONDS }
        if timestamps.size >= MAX_REQUESTS
          raise "Rate limit exceeded for #{ip}"
        end
        timestamps << now
      end
    end
  end
end
