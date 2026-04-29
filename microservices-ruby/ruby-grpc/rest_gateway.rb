require 'grpc'
require 'securerandom'
require_relative 'models'

class OrderServiceGateway
  class << self
    def create_order(customer, item, quantity = 1)
      order = OrderModel.create(
        customer: customer,
        item: item,
        quantity: quantity
      )

      {
        id: order.id,
        customer: order.customer,
        item: order.item,
        quantity: order.quantity,
        status: order.status,
        timestamp: order.timestamp
      }
    end

    def get_orders_by_customer(customer)
      orders = OrderModel.by_customer(customer)
      orders.map do |order|
        {
          id: order.id,
          customer: order.customer,
          item: order.item,
          quantity: order.quantity,
          status: order.status,
          timestamp: order.timestamp
        }
      end
    end
  end
end
