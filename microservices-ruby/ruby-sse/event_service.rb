require "thread"
require "uuid"
require_relative "models"

class EventService
  include Singleton

  MAX_EVENTS = 1000
  PUBLISH_INTERVAL = 2

  def initialize
    @events = []
    @mutex = Mutex.new
    @subscribers = []
    @running = false
    @producer_thread = nil
  end

  def start
    return if @running
    @running = true
    @producer_thread = Thread.new { auto_produce }
    logger.info "[EventService] started"
  end

  def stop
    @running = false
    @producer_thread&.join(2)
    logger.info "[EventService] stopped"
  end

  def subscribe
    queue = Queue.new
    @mutex.synchronize { @subscribers << queue }
    queue
  end

  def unsubscribe(queue)
    @mutex.synchronize { @subscribers.delete(queue) }
  end

  def publish(type:, payload:)
    event = Event.new(
      id: UUID.generate,
      type: type,
      payload: payload,
      timestamp: Time.now.iso8601(3),
    )
    @mutex.synchronize do
      @events << event
      @events.shift while @events.size > MAX_EVENTS
      @subscribers.each { |q| q << event.to_h }
    end
    event
  end

  def recent_events(limit = 50)
    @mutex.synchronize { @events.last(limit).map(&:to_h) }
  end

  def event_count
    @mutex.synchronize { @events.size }
  end

  private

  def auto_produce
    types = %w[order payment shipping notification]
    while @running
      type = types.sample
      publish(
        type: type,
        payload: { message: "Auto-generated #{type} event", sequence: event_count },
      )
      sleep PUBLISH_INTERVAL
    end
  end
end
