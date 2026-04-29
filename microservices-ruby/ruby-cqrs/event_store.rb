class Event
  attr_reader :aggregate_id, :event_type, :data, :timestamp, :version

  def initialize(aggregate_id:, event_type:, data:, version:)
    @aggregate_id = aggregate_id
    @event_type = event_type
    @data = data
    @timestamp = Time.now.utc.iso8601
    @version = version
  end

  def to_h
    {
      aggregate_id: @aggregate_id,
      event_type: @event_type,
      data: @data,
      timestamp: @timestamp,
      version: @version
    }
  end
end

class EventStore
  def initialize
    @events = []
    @mutex = Mutex.new
  end

  def append(event)
    @mutex.synchronize do
      @events << event
      puts "[EventStore] Appended: #{event.event_type} for #{event.aggregate_id} (v#{event.version})"
    end
  end

  def get_events(aggregate_id)
    @mutex.synchronize do
      @events.select { |e| e.aggregate_id == aggregate_id }
    end
  end

  def all_events
    @mutex.synchronize do
      @events.dup
    end
  end

  def clear
    @mutex.synchronize do
      @events.clear
    end
  end
end
