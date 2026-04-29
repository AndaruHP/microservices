class Bulkhead
  def initialize(name:, max_concurrent: 10)
    @name = name
    @max_concurrent = max_concurrent
    @current = 0
    @mutex = Mutex.new
    @condition = ConditionVariable.new
  end

  def execute
    @mutex.synchronize do
      while @current >= @max_concurrent
        puts "[Bulkhead] #{@name} at capacity (#{@current}/#{@max_concurrent}), waiting..."
        @condition.wait(@mutex, 5)
      end

      @current += 1
      puts "[Bulkhead] #{@name} executing (#{@current}/#{@max_concurrent})"
    end

    begin
      yield
    ensure
      @mutex.synchronize do
        @current -= 1
        puts "[Bulkhead] #{@name} completed (#{@current}/#{@max_concurrent})"
        @condition.broadcast
      end
    end
  end

  def stats
    @mutex.synchronize do
      {
        name: @name,
        current: @current,
        max_concurrent: @max_concurrent,
        available: @max_concurrent - @current
      }
    end
  end
end
