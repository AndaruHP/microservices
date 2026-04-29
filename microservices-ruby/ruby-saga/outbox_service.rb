require_relative "repository"

class OutboxService
  class << self
    def publish_pending(broadcaster)
      events = Repository.pending_outbox_events
      events.each do |event|
        begin
          broadcaster.call(event.event_type, event.payload)
          Repository.mark_outbox_sent(event.id)
        rescue => e
          logger.error "[Outbox] Failed to publish event #{event.id}: #{e.message}"
        end
      end
      events.size
    end
  end
end
