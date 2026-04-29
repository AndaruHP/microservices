require "json"
require_relative "order_service"
require_relative "metrics"

class OrderHandler
  def self.register(app, logger)
    service = OrderService.new

    app.post "/orders" do
      content_type :json
      begin
        body = JSON.parse(request.body.read)
        required = %w[customer product amount]
        missing = required.reject { |f| body[f] }
        if missing.any?
          status 400
          return { error: "Missing required fields", fields: missing }.to_json
        end

        order = service.create_order(body)
        Metrics.orders_created_total.increment
        Metrics.order_amount_sum.increment(labels: { currency: "USD" }, by: order.amount)
        Metrics.active_orders.set(service.count)

        logger.info "Order created: id=#{order.id}, customer=#{order.customer}"
        status 201
        order.to_h.to_json
      rescue JSON::ParserError
        status 400
        { error: "Invalid JSON" }.to_json
      rescue => e
        logger.error "Failed to create order: #{e.message}"
        status 500
        { error: "Internal Server Error" }.to_json
      end
    end

    app.get "/orders/:orderId" do
      content_type :json
      order = service.get_order(params[:orderId])
      if order
        order.to_h.to_json
      else
        status 404
        { error: "Order not found", orderId: params[:orderId] }.to_json
      end
    end

    app.get "/orders/count" do
      content_type :json
      { count: service.count }.to_json
    end

    app.get "/metrics" do
      content_type "text/plain"
      Metrics.to_s
    end
  end
end
