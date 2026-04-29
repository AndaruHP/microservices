require "json"

class Health
  def self.register(app, logger)
    app.get "/health" do
      content_type :json
      begin
        status = {
          status: "healthy",
          timestamp: Time.now.utc.iso8601,
          uptime: Process.clock_gettime(Process::CLOCK_MONOTONIC) - @start_time.to_f,
          checks: {
            memory: check_memory,
            uptime: check_uptime
          }
        }
        logger.info "Health check: healthy"
        status.to_json
      rescue => e
        logger.error "Health check failed: #{e.message}"
        status 503
        { status: "unhealthy", error: e.message }.to_json
      end
    end

    @start_time = Process.clock_gettime(Process::CLOCK_MONOTONIC)
  end

  def self.check_memory
    rss = `ps -o rss= -p #{Process.pid}`.to_i rescue 0
    { status: rss > 0 ? "ok" : "unknown", rss_kb: rss }
  end

  def self.check_uptime
    uptime = Process.clock_gettime(Process::CLOCK_MONOTONIC) - @start_time.to_f
    { status: uptime > 0 ? "ok" : "error", uptime_seconds: uptime.round(2) }
  end

  class << self
    attr_accessor :start_time
  end
end
