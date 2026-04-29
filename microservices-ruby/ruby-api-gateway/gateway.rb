require "net/http"
require "uri"
require "json"
require_relative "config"

class Gateway
  class << self
    def proxy_request(service_name, request, response)
      config = GatewayConfig.upstreams[service_name]
      raise "Unknown service: #{service_name}" unless config

      CircuitBreaker.call(service_name) do
        uri = URI.parse("#{config[:url]}#{request.path_info}")
        uri.query = request.query_string if request.query_string

        http = Net::HTTP.new(uri.host, uri.port)
        http.read_timeout = config[:timeout] || 5
        http.open_timeout = 2

        http_request = build_request(request, uri)
        http_response = http.request(http_request)

        response.status = http_response.code.to_i
        response.body = http_response.body
        http_response.each_header { |k, v| response.headers[k] = v }
      end
    rescue => e
      logger.error "[Gateway] #{service_name}: #{e.message}"
      raise
    end

    private

    def build_request(request, uri)
      case request.request_method
      when "GET"
        Net::HTTP::Get.new(uri.request_uri)
      when "POST"
        req = Net::HTTP::Post.new(uri.request_uri)
        req.body = request.body.read
        req
      when "PUT"
        req = Net::HTTP::Put.new(uri.request_uri)
        req.body = request.body.read
        req
      when "DELETE"
        Net::HTTP::Delete.new(uri.request_uri)
      else
        Net::HTTP::Get.new(uri.request_uri)
      end
    end
  end
end

class CircuitBreaker
  FAILURE_THRESHOLD = 5
  RECOVERY_TIMEOUT = 30

  @states = Hash.new { |h, k| h[k] = { failures: 0, last_failure: nil, state: :closed } }
  @mutex = Mutex.new

  class << self
    def call(service_name)
      state = @states[service_name]

      if state[:state] == :open
        if Time.now - state[:last_failure] > RECOVERY_TIMEOUT
          state[:state] = :half_open
        else
          raise "Circuit breaker open for #{service_name}"
        end
      end

      begin
        result = yield
        @mutex.synchronize do
          state[:failures] = 0
          state[:state] = :closed
        end
        result
      rescue => e
        @mutex.synchronize do
          state[:failures] += 1
          state[:last_failure] = Time.now
          state[:state] = :open if state[:failures] >= FAILURE_THRESHOLD
        end
        raise e
      end
    end
  end
end
