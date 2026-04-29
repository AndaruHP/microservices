require "sequel"
require "uuid"

class Order < Sequel::Model(:orders)
  def to_h
    {
      id: id,
      customer: customer,
      items: items,
      total: total,
      status: status,
      created_at: created_at,
      updated_at: updated_at,
    }
  end
end

class OutboxEvent < Sequel::Model(:outbox_events)
  def to_h
    {
      id: id,
      event_type: event_type,
      aggregate_id: aggregate_id,
      payload: payload,
      status: status,
      created_at: created_at,
    }
  end
end
