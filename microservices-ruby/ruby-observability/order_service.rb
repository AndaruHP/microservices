require_relative "models"

class OrderService
  def initialize
    @orders = {}
    @counter = 0
    @mutex = Mutex.new
  end

  def create_order(attrs)
    @mutex.synchronize do
      @counter += 1
      order = Order.new(
        id: @counter,
        customer: attrs["customer"],
        product: attrs["product"],
        amount: attrs["amount"].to_f,
        status: "created",
        created_at: Time.now.utc.iso8601
      )
      @orders[order.id] = order
      order
    end
  end

  def get_order(order_id)
    @orders[order_id.to_i]
  end

  def count
    @orders.size
  end
end
