class Retry
  def initialize(name:, max_retries: 3, initial_delay: 1, multiplier: 2, max_delay: 30)
    @name = name
    @max_retries = max_retries
    @initial_delay = initial_delay
    @multiplier = multiplier
    @max_delay = max_delay
  end

  def execute
    last_exception = nil
    delay = @initial_delay

    (@max_retries + 1).times do |attempt|
      begin
        return yield
      rescue => e
        last_exception = e

        if attempt < @max_retries
          puts "[Retry] #{@name} attempt #{attempt + 1} failed: #{e.message}, retrying in #{delay}s..."
          sleep(delay)
          delay = [delay * @multiplier, @max_delay].min
        end
      end
    end

    puts "[Retry] #{@name} exhausted after #{@max_retries} retries"
    raise last_exception
  end
end
