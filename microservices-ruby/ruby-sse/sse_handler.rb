require "json"

class SSEHandler
  def initialize(filter_type = nil)
    @filter_type = filter_type
    @queue = EventService.instance.subscribe
  end

  def stream
    headers "Content-Type" => "text/event-stream",
            "Cache-Control" => "no-cache",
            "Connection" => "keep-alive",
            "X-Accel-Buffering" => "no"

    stream keep_open: true do |out|
      EventService.instance.subscribe
      loop do
        begin
          event = @queue.pop
          next unless event

          if @filter_type.nil? || event["type"] == @filter_type
            out.write format_event(event)
          end
        rescue IOError, Errno::EPIPE
          break
        rescue => e
          puts "[SSE] Error: #{e.message}"
        end
      end
    ensure
      EventService.instance.unsubscribe(@queue)
    end
  end

  private

  def format_event(event)
    lines = []
    lines << "id: #{event["id"]}"
    lines << "event: #{event["type"]}"
    lines << "data: #{JSON.generate(event["payload"])}"
    lines << ""
    lines << ""
    lines.join("\n")
  end
end
