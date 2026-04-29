class EventListener
  include Singleton

  def initialize
    @running = false
    @thread = nil
  end

  def start(brokers)
    return if @running
    @running = true
    @thread = Thread.new do
      loop do
        begin
          count = OutboxService.publish_pending(method(:publish_to_kafka))
          sleep 2 if count == 0
        rescue => e
          logger.error "[EventListener] Error: #{e.message}"
          sleep 5
        end
      end
    end
    logger.info "[EventListener] started"
  end

  def stop
    @running = false
    @thread&.join(5)
    logger.info "[EventListener] stopped"
  end

  private

  def publish_to_kafka(event_type, payload)
    puts "[Kafka] Publishing #{event_type}: #{payload}"
  end
end
