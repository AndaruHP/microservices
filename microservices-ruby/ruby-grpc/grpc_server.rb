require 'grpc'
require 'securerandom'
require_relative 'models'

module Order
  # Generated stubs would normally come from protoc compilation.
  # We implement the service directly for demonstration.

  class OrderService < OrderService::Service
    def create_order(request, _call)
      order = OrderModel.create(
        customer: request.customer,
        item: request.item,
        quantity: request.quantity
      )

      Order::CreateOrderResponse.new(
        id: order.id,
        customer: order.customer,
        item: order.item,
        quantity: order.quantity,
        status: order.status,
        timestamp: order.timestamp
      )
    end

    def get_orders_by_customer(request, _call)
      orders = OrderModel.by_customer(request.customer)

      orders.map do |order|
        Order::OrderResponse.new(
          id: order.id,
          customer: order.customer,
          item: order.item,
          quantity: order.quantity,
          status: order.status,
          timestamp: order.timestamp
        )
      end
    end

    def bulk_create_orders(requests, _call)
      order_ids = []

      requests.each do |request|
        order = OrderModel.create(
          customer: request.customer,
          item: request.item,
          quantity: request.quantity
        )
        order_ids << order.id
      end

      Order::BulkCreateResponse.new(
        total_created: order_ids.size,
        order_ids: order_ids
      )
    end

    def interactive_orders(requests, call)
      requests.each do |request|
        if request.has_create
          order = OrderModel.create(
            customer: request.create.customer,
            item: request.create.item,
            quantity: request.create.quantity
          )

          call.write(
            Order::InteractiveOrderResponse.new(
              message: "Order created: #{order.id}",
              orders: [
                Order::OrderResponse.new(
                  id: order.id,
                  customer: order.customer,
                  item: order.item,
                  quantity: order.quantity,
                  status: order.status,
                  timestamp: order.timestamp
                )
              ]
            )
          )
        elsif request.has_query
          orders = OrderModel.by_customer(request.query)
          responses = orders.map do |order|
            Order::OrderResponse.new(
              id: order.id,
              customer: order.customer,
              item: order.item,
              quantity: order.quantity,
              status: order.status,
              timestamp: order.timestamp
            )
          end

          call.write(
            Order::InteractiveOrderResponse.new(
              message: "Found #{orders.size} orders for #{request.query}",
              orders: responses
            )
          )
        end
      end
    end
  end
end
