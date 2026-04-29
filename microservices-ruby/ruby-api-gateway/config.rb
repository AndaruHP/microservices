class GatewayConfig
  START_TIME = Time.now

  class << self
    def start_time
      START_TIME
    end

    def upstreams
      {
        "orders" => {
          url: ENV["ORDERS_SERVICE_URL"] || "http://localhost:8081",
          timeout: 5,
        },
        "users" => {
          url: ENV["USERS_SERVICE_URL"] || "http://localhost:8082",
          timeout: 5,
        },
        "products" => {
          url: ENV["PRODUCTS_SERVICE_URL"] || "http://localhost:8083",
          timeout: 5,
        },
      }
    end

    def routes
      {
        "/api/orders/**" => "orders",
        "/api/users/**" => "users",
        "/api/products/**" => "products",
      }
    end
  end
end
