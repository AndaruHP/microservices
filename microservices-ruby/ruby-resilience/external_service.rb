class ExternalService
  def initialize
    @call_count = 0
    @fail_mode = false
    @mutex = Mutex.new
  end

  def call
    @mutex.synchronize do
      @call_count += 1
      count = @call_count
    end

    if @fail_mode
      puts "[ExternalService] Call ##{count} FAILED (fail mode)"
      raise "External service unavailable"
    end

    puts "[ExternalService] Call ##{count} succeeded"
    { status: "ok", call_count: count, timestamp: Time.now.iso8601 }
  end

  def fail!
    @mutex.synchronize { @fail_mode = true }
    puts "[ExternalService] Switched to FAIL mode"
  end

  def recover!
    @mutex.synchronize { @fail_mode = false }
    puts "[ExternalService] Switched to RECOVER mode"
  end

  def call_count
    @mutex.synchronize { @call_count }
  end

  def status
    @mutex.synchronize do
      {
        call_count: @call_count,
        fail_mode: @fail_mode,
        status: @fail_mode ? "failing" : "healthy"
      }
    end
  end
end
