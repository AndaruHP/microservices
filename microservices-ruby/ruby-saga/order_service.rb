require "uuid"
require_relative "repository"
require_relative "saga_service"

class OrderService
  class << self
    def create_order(customer:, items:, total:)
      order_id = UUID.generate

      SagaService.execute(order_id, customer, items, total)

      Repository.create_order(
        order_id: order_id,
        customer: customer,
        items: items,
        total: total,
      )

      Repository.insert_outbox(
        event_type: "order.created",
        aggregate_id: order_id,
        payload: { order_id: order_id, customer: customer, total: total },
      )

      Repository.find_order(order_id)
    end
  end
end
