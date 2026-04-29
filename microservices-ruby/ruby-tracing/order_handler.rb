require "json"
require_relative "order_service"
require_relative "tracing"

class OrderHandler
  def self.register(app, logger)
    service = OrderService.new

    app.post "/orders" do
      content_type :json
      Tracing.in_span("create_order") do |span|
        begin
          body = JSON.parse(request.body.read)
          required = %w[customer product amount]
          missing = required.reject { |f| body[f] }
          if missing.any?
            span.set_status(OpenTelemetry::Trace::Status.error, "Missing fields")
            status 400
            return { error: "Missing required fields", fields: missing }.to_json
          end

          order = service.create_order(body)
          span.set_attribute("order.id", order.id.to_s)
          span.set_attribute("order.customer", order.customer)
          span.set_attribute("order.amount", order.amount.to_s)

          logger.info "Order created: id=#{order.id}"
          status 201
          order.to_h.to_json
        rescue JSON::ParserError
          span.set_status(OpenTelemetry::Trace::Status.error, "Invalid JSON")
          status 400
          { error: "Invalid JSON" }.to_json
        rescue => e
          Tracing.record_error(e)
          logger.error "Failed to create order: #{e.message}"
          status 500
          { error: "Internal Server Error" }.to_json
        end
      end
    end

    app.get "/orders/:orderId" do
      content_type :json
      Tracing.in_span("get_order") do |span|
        span.set_attribute("order.id", params[:orderId])
        order = service.get_order(params[:orderId])
        if order
          span.set_attribute("order.found", "true")
          order.to_h.to_json
        else
          span.set_status(OpenTelemetry::Trace::Status.error, "Not found")
          status 404
          { error: "Order not found", orderId: params[:orderId] }.to_json
        end
      end
    end
  end
end
