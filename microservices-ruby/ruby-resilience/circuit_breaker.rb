class CircuitBreaker
  STATES = { CLOSED: :closed, OPEN: :open, HALF_OPEN: :half_open }.freeze

  def initialize(name:, failure_threshold: 5, recovery_timeout: 30, monitor: nil)
    @name = name
    @failure_threshold = failure_threshold
    @recovery_timeout = recovery_timeout
    @state = STATES[:CLOSED]
    @failure_count = 0
    @success_count = 0
    @last_failure_time = nil
    @monitor = monitor
    @mutex = Mutex.new
  end

  def execute
    @mutex.synchronize { check_state }

    begin
      result = yield
      @mutex.synchronize { record_success }
      result
    rescue => e
      @mutex.synchronize { record_failure }
      raise
    end
  end

  def state
    @mutex.synchronize { @state }
  end

  def stats
    @mutex.synchronize do
      {
        name: @name,
        state: @state,
        failure_count: @failure_count,
        success_count: @success_count,
        failure_threshold: @failure_threshold,
        recovery_timeout: @recovery_timeout
      }
    end
  end

  def reset
    @mutex.synchronize do
      @state = STATES[:CLOSED]
      @failure_count = 0
      @success_count = 0
      @last_failure_time = nil
      puts "[CircuitBreaker] #{@name} reset to CLOSED"
    end
  end

  private

  def check_state
    if @state == STATES[:OPEN] && @last_failure_time
      elapsed = Time.now - @last_failure_time
      if elapsed >= @recovery_timeout
        @state = STATES[:HALF_OPEN]
        puts "[CircuitBreaker] #{@name} -> HALF_OPEN (trying recovery)"
      end
    end

    raise CircuitBreakerOpenError, "Circuit breaker #{@name} is OPEN" if @state == STATES[:OPEN]
  end

  def record_success
    @success_count += 1

    if @state == STATES[:HALF_OPEN]
      @state = STATES[:CLOSED]
      @failure_count = 0
      puts "[CircuitBreaker] #{@name} -> CLOSED (recovered)"
    end
  end

  def record_failure
    @failure_count += 1
    @last_failure_time = Time.now

    if @failure_count >= @failure_threshold
      @state = STATES[:OPEN]
      puts "[CircuitBreaker] #{@name} -> OPEN (#{@failure_count} failures)"
    end
  end
end

class CircuitBreakerOpenError < StandardError; end
