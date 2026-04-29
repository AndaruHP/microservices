class RateLimiter
  def initialize(name:, max_requests:, window_seconds:)
    @name = name
    @max_requests = max_requests
    @window_seconds = window_seconds
    @requests = []
    @mutex = Mutex.new
  end

  def allow?
    @mutex.synchronize do
      now = Time.now
      @requests.reject! { |t| now - t > @window_seconds }

      if @requests.length >= @max_requests
        oldest = @requests.first
        wait_time = @window_seconds - (now - oldest)
        puts "[RateLimiter] #{@name} exceeded (#{@requests.length}/#{@max_requests}), retry after #{wait_time.round(1)}s"
        false
      else
        @requests << now
        puts "[RateLimiter] #{@name} allowed (#{@requests.length}/#{@max_requests})"
        true
      end
    end
  end

  def stats
    @mutex.synchronize do
      now = Time.now
      @requests.reject! { |t| now - t > @window_seconds }
      {
        name: @name,
        current_requests: @requests.length,
        max_requests: @max_requests,
        window_seconds: @window_seconds
      }
    end
  end
end
