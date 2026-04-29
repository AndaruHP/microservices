require_relative "repository"

class SagaService
  STEPS = [
    { name: "create_order", action: :step_create_order, compensate: :compensate_cancel_order },
    { name: "process_payment", action: :step_process_payment, compensate: :compensate_refund_payment },
    { name: "ship_order", action: :step_ship_order, compensate: :compensate_cancel_order },
  ]

  class << self
    def execute(order_id, customer, items, total)
      completed_steps = []

      STEPS.each do |step|
        begin
          send(step[:action], order_id, customer, items, total)
          completed_steps << step
          Repository.update_order_status(order_id: order_id, status: step[:name].gsub("_", "."))
        rescue => e
          logger.error "[Saga] Step #{step[:name]} failed: #{e.message}"
          compensate(completed_steps.reverse, order_id, customer, items, total)
          raise
        end
      end

      Repository.update_order_status(order_id: order_id, status: "completed")
    end

    private

    def step_create_order(order_id, customer, items, total)
      puts "[Saga] Step 1: Creating order #{order_id} for #{customer}"
      Repository.insert_outbox(
        event_type: "order.step.created",
        aggregate_id: order_id,
        payload: { step: "create_order", order_id: order_id },
      )
    end

    def step_process_payment(order_id, customer, items, total)
      puts "[Saga] Step 2: Processing payment for order #{order_id}"
      Repository.insert_outbox(
        event_type: "order.step.paid",
        aggregate_id: order_id,
        payload: { step: "process_payment", order_id: order_id, amount: total },
      )
    end

    def step_ship_order(order_id, customer, items, total)
      puts "[Saga] Step 3: Shipping order #{order_id}"
      Repository.insert_outbox(
        event_type: "order.step.shipped",
        aggregate_id: order_id,
        payload: { step: "ship_order", order_id: order_id },
      )
    end

    def compensate(steps, order_id, customer, items, total)
      puts "[Saga] Compensating #{steps.size} steps for order #{order_id}"
      steps.each do |step|
        begin
          send(step[:compensate], order_id, customer, items, total)
          Repository.insert_outbox(
            event_type: "order.compensated",
            aggregate_id: order_id,
            payload: { step: step[:name], compensation: true, order_id: order_id },
          )
        rescue => e
          logger.error "[Saga] Compensation failed for #{step[:name]}: #{e.message}"
        end
      end
      Repository.update_order_status(order_id: order_id, status: "compensated")
    end

    def compensate_refund_payment(order_id, customer, items, total)
      puts "[Saga] Compensating: Refunding payment for order #{order_id}"
    end

    def compensate_cancel_order(order_id, customer, items, total)
      puts "[Saga] Compensating: Cancelling order #{order_id}"
      Repository.update_order_status(order_id: order_id, status: "cancelled")
    end
  end
end
