require "prometheus/client"
require "prometheus/client/render"

class Metrics
  REGISTRY = Prometheus::Client::Registry.new

  def self.init
    @http_requests_total = Prometheus::Client::Counter.new(
      :http_requests_total,
      help: "Total number of HTTP requests",
      labels: [:method, :path],
      registry: REGISTRY
    )

    @http_request_duration = Prometheus::Client::Histogram.new(
      :http_request_duration_seconds,
      help: "HTTP request duration in seconds",
      buckets: [0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0],
      registry: REGISTRY
    )

    @orders_created_total = Prometheus::Client::Counter.new(
      :orders_created_total,
      help: "Total number of orders created",
      registry: REGISTRY
    )

    @order_amount_sum = Prometheus::Client::Counter.new(
      :order_amount_total,
      help: "Total order amount",
      labels: [:currency],
      registry: REGISTRY
    )

    @active_orders = Prometheus::Client::Gauge.new(
      :active_orders,
      help: "Current number of active orders",
      registry: REGISTRY
    )

    REGISTRY.register(@http_requests_total)
    REGISTRY.register(@http_request_duration)
    REGISTRY.register(@orders_created_total)
    REGISTRY.register(@order_amount_sum)
    REGISTRY.register(@active_orders)
  end

  def self.http_requests_total
    @http_requests_total
  end

  def self.http_request_duration
    @http_request_duration
  end

  def self.orders_created_total
    @orders_created_total
  end

  def self.order_amount_sum
    @order_amount_sum
  end

  def self.active_orders
    @active_orders
  end

  def self.app_errors_total
    @app_errors_total ||= Prometheus::Client::Counter.new(
      :app_errors_total,
      help: "Total number of application errors",
      labels: [:error],
      registry: REGISTRY
    ).tap { |c| REGISTRY.register(c) }
  end

  def self.to_s
    Prometheus::Client::Render.multiple(REGISTRY)
  end
end
