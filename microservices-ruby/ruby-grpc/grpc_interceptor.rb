require 'grpc'
require 'logger'

class GrpcInterceptor < GRPC::ServerInterceptor
  def initialize
    @logger = Logger.new($stdout)
    @logger.progname = 'grpc-interceptor'
  end

  def request_response(request:, call:, method:)
    @logger.info "RPC: #{method.name} called by #{call.peer}"
    start_time = Time.now
    result = yield
    elapsed = Time.now - start_time
    @logger.info "RPC: #{method.name} completed in #{(elapsed * 1000).round(2)}ms"
    result
  end

  def server_streamer(request:, call:, method:)
    @logger.info "RPC Stream: #{method.name} called by #{call.peer}"
    yield
  end

  def client_streamer(requests:, call:, method:)
    @logger.info "RPC Client Stream: #{method.name} called by #{call.peer}"
    yield
  end

  def bidi_streamer(requests:, call:, method:)
    @logger.info "RPC Bidi Stream: #{method.name} called by #{call.peer}"
    yield
  end
end
