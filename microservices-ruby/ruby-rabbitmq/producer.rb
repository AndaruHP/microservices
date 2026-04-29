require 'bunny'
require 'json'
require 'logger'
require_relative 'config'

class RabbitMQProducer
  class << self
    def publish(payload)
      channel = rabbit_channel
      exchange = channel.topic(
        RabbitMQConfig::EXCHANGE_NAME,
        durable: true,
        auto_delete: false
      )

      message = JSON.generate(payload)
      exchange.publish(message, routing_key: 'order.created', persistent: true)

      true
    rescue StandardError => e
      raise "RabbitMQ publish error: #{e.message}"
    end

    def connected?
      begin
        session = Bunny.new(
          hostname: RabbitMQConfig::HOST,
          port: RabbitMQConfig::PORT,
          vhost: RabbitMQConfig::VHOST,
          user: RabbitMQConfig::USER,
          pass: RabbitMQConfig::PASS
        )
        session.start
        session.close
        true
      rescue StandardError
        false
      end
    end

    private

    def rabbit_channel
      session = Bunny.new(
        hostname: RabbitMQConfig::HOST,
        port: RabbitMQConfig::PORT,
        vhost: RabbitMQConfig::VHOST,
        user: RabbitMQConfig::USER,
        pass: RabbitMQConfig::PASS
      )
      session.start
      session.create_channel
    end
  end
end
