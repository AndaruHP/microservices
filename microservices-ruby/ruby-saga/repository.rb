require "sequel"

class Repository
  class << self
    def create_tables
      DB.create_table?(:orders) do
        primary_key :id
        String :order_id, null: false, unique: true
        String :customer, null: false
        Json :items, null: false
        Float :total, null: false
        String :status, null: false, default: "pending"
        DateTime :created_at, null: false
        DateTime :updated_at, null: false
      end

      DB.create_table?(:outbox_events) do
        primary_key :id
        String :event_type, null: false
        String :aggregate_id, null: false
        Json :payload, null: false
        String :status, null: false, default: "pending"
        DateTime :created_at, null: false
      end
    end

    def create_order(order_id:, customer:, items:, total:)
      now = Time.now
      DB[:orders].insert(
        order_id: order_id,
        customer: customer,
        items: items.to_json,
        total: total,
        status: "pending",
        created_at: now,
        updated_at: now,
      )
      find_order(order_id)
    end

    def update_order_status(order_id:, status:)
      now = Time.now
      DB[:orders].where(order_id: order_id).update(
        status: status,
        updated_at: now,
      )
      find_order(order_id)
    end

    def find_order(order_id)
      row = DB[:orders].where(order_id: order_id).first
      return nil unless row
      OpenStruct.new(row.transform_keys(&:to_s))
    end

    def all_orders
      DB[:orders].order(:created_at).map do |row|
        OpenStruct.new(row.transform_keys(&:to_s)).tap do |o|
          o.items = JSON.parse(o.items) if o.items.is_a?(String)
        end
      end
    end

    def insert_outbox(event_type:, aggregate_id:, payload:)
      DB[:outbox_events].insert(
        event_type: event_type,
        aggregate_id: aggregate_id,
        payload: payload.to_json,
        status: "pending",
        created_at: Time.now,
      )
    end

    def pending_outbox_events(limit: 10)
      DB[:outbox_events]
        .where(status: "pending")
        .order(:created_at)
        .limit(limit)
        .map { |row| OpenStruct.new(row.transform_keys(&:to_s)) }
    end

    def mark_outbox_sent(event_id)
      DB[:outbox_events].where(id: event_id).update(status: "sent")
    end
  end
end
