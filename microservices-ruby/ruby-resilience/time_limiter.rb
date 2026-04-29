class TimeLimiter
  def initialize(name:, timeout_seconds:)
    @name = name
    @timeout_seconds = timeout_seconds
  end

  def execute
    require "timeout"

    begin
      Timeout.timeout(@timeout_seconds) do
        yield
      end
    rescue Timeout::Error
      puts "[TimeLimiter] #{@name} timed out after #{@timeout_seconds}s"
      raise TimeLimitExceededError, "Operation timed out after #{@timeout_seconds} seconds"
    end
  end
end

class TimeLimitExceededError < StandardError; end
